// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The browser's SQLite engine: `@sqlite.org/sqlite-wasm` persisted in OPFS
 * and run in a Worker. This is the host side of the core's `SqlDriver` port
 * on the web, and nothing more: the schema, the migrations and every query
 * live in the Rust core (`onspot-adapter-repo-sql`), which runs them through
 * `core-client/sqlHost.ts`. The desktop and Android apps open the database
 * natively in Rust and never load this module.
 *
 * Requires cross-origin isolation (COOP/COEP) for the OPFS primitives.
 */

import { DatabaseImportError, type SqlStatement, type SqlValue } from './types';
import SqliteWorker from './sqlite.worker?worker';

interface WorkerResponse {
	id: number;
	ok: boolean;
	rows?: Record<string, unknown>[];
	bytes?: Uint8Array;
	error?: string;
	errorName?: string;
	storage?: boolean;
	rolledBack?: boolean;
	invalid?: boolean;
}

type WorkerOperation = 'execute' | 'select' | 'export' | 'import' | 'batch';

/** The open browser database: SQL for the core, and whole-file export/import for backups. */
export interface BrowserDatabase {
	execute(sql: string, params?: SqlValue[]): Promise<void>;
	select<T>(sql: string, params?: SqlValue[]): Promise<T[]>;
	/** Runs the statements as one transaction. */
	batch(statements: SqlStatement[]): Promise<void>;
	/** The whole database as a standard SQLite file. */
	exportBytes(): Promise<Uint8Array>;
	/**
	 * Replaces the database file with a standard SQLite image. The core
	 * migrates the restored schema afterwards.
	 *
	 * @throws DatabaseImportError with what happened to the previous data.
	 */
	importBytes(bytes: Uint8Array): Promise<void>;
	close(): Promise<void>;
}

/** Promise-based request/response wrapper around the SQLite Worker. */
class WorkerDatabase implements BrowserDatabase {
	private readonly worker: Worker;
	private readonly pending = new Map<
		number,
		{ resolve: (response: WorkerResponse) => void; reject: (error: Error) => void }
	>();
	private nextId = 1;

	constructor() {
		this.worker = new SqliteWorker();
		this.worker.onmessage = (event: MessageEvent<WorkerResponse>) => this.settle(event.data);
		this.worker.onerror = (event) => {
			const error = new Error(event.message || 'SQLite worker crashed');
			for (const { reject } of this.pending.values()) reject(error);
			this.pending.clear();
		};
	}

	private settle(response: WorkerResponse): void {
		const entry = this.pending.get(response.id);
		if (!entry) return;
		this.pending.delete(response.id);

		if (response.ok) {
			entry.resolve(response);
			return;
		}
		// An import failure says whether the previous data survived.
		const isImportFailure = response.rolledBack !== undefined;
		entry.reject(
			isImportFailure
				? new DatabaseImportError(
						response.error ?? 'The backup could not be restored.',
						Boolean(response.storage),
						Boolean(response.rolledBack),
						response.bytes,
						Boolean(response.invalid)
					)
				: workerError(response)
		);
	}

	private request(
		op: WorkerOperation,
		{ sql = '', params = [], bytes, statements }: { sql?: string; params?: SqlValue[]; bytes?: Uint8Array; statements?: SqlStatement[] } = {}
	): Promise<WorkerResponse> {
		const id = this.nextId++;
		return new Promise((resolve, reject) => {
			this.pending.set(id, { resolve, reject });
			this.worker.postMessage({ id, op, sql, params, bytes, statements }, bytes ? [bytes.buffer] : []);
		});
	}

	async execute(sql: string, params: SqlValue[] = []): Promise<void> {
		await this.request('execute', { sql, params });
	}

	async select<T>(sql: string, params: SqlValue[] = []): Promise<T[]> {
		const response = await this.request('select', { sql, params });
		return (response.rows ?? []) as T[];
	}

	async batch(statements: SqlStatement[]): Promise<void> {
		await this.request('batch', { statements });
	}

	async exportBytes(): Promise<Uint8Array> {
		const response = await this.request('export');
		if (!response.bytes) throw new Error('SQLite export returned no data.');
		return response.bytes;
	}

	async importBytes(bytes: Uint8Array): Promise<void> {
		await this.request('import', { bytes });
	}

	async close(): Promise<void> {
		this.worker.terminate();
	}
}

/** A failed request's error, keeping the name the worker saw (`UnknownError`, …). */
function workerError(response: WorkerResponse): Error {
	const error = new Error(response.error ?? 'SQLite worker error');
	if (response.errorName) error.name = response.errorName;
	return error;
}

/** Waits between attempts: short for ordinary hiccups, longer while a previous page lets go of the file. */
const RETRY_DELAYS_MS = [150, 300, 600, 1000, 1500];

/** Quick retries for failures other than a lock held elsewhere. */
const QUICK_RETRIES = 2;

let opening: Promise<BrowserDatabase> | null = null;

/** What a page says when another tab has the database. */
const OPEN_ELSEWHERE = 'onspot is already open in another tab or window. Close it, then reload this page.';

/**
 * The Web Lock a page holds for as long as it may use the database. OPFS
 * access handles are exclusive too, but browsers word that clash differently
 * (Chrome and Firefox name it; Zen has said only "Unknown failure"), so the
 * lock is what tells a page that another tab has the database.
 */
const DATABASE_LOCK = 'onspot-database';

/** Whether this page holds `DATABASE_LOCK` (it keeps it until it unloads). */
let claimed = false;

/**
 * Opens the page's one database, shared by every caller. A failed open is not
 * kept, so a transient OPFS hand-off error can be retried without a reload.
 */
export function openBrowserDatabase(): Promise<BrowserDatabase> {
	if (!opening) {
		opening = openWithRetries();
		void opening.catch(() => {
			opening = null;
		});
	}
	return opening;
}

/**
 * OPFS access handles are exclusive: while another tab (or a page that is still
 * unloading) holds the database, opening it fails with `NoModificationAllowedError`.
 */
function isLockedElsewhere(error: unknown): boolean {
	const message = error instanceof Error ? `${error.name} ${error.message}` : String(error);
	return /NoModificationAllowed|No modification allowed|another open Access Handle/i.test(message);
}

/**
 * Firefox rejects an OPFS request it has no specific error for with a bare
 * `UnknownError: Unknown failure`. It is not a lock (that one is named), but it
 * can pass, so it gets the same patient retries.
 */
function isUnexplainedStorageFailure(error: unknown): boolean {
	return error instanceof Error && error.name === 'UnknownError';
}

/**
 * Takes `DATABASE_LOCK` for this page, waiting a little for a page that is
 * still unloading to let go of it. False when another tab keeps it. Browsers
 * without Web Locks rely on the OPFS lock alone.
 */
async function claimDatabase(): Promise<boolean> {
	if (claimed || !navigator.locks) return true;

	for (let attempt = 0; attempt <= RETRY_DELAYS_MS.length; attempt++) {
		claimed = await new Promise<boolean>((resolve) => {
			void navigator.locks.request(DATABASE_LOCK, { ifAvailable: true }, (lock) => {
				resolve(lock !== null);
				// A lock is held until its callback settles: never, so until the page unloads.
				return lock ? new Promise<never>(() => undefined) : undefined;
			});
		});
		if (claimed) return true;
		if (attempt < RETRY_DELAYS_MS.length) await sleep(RETRY_DELAYS_MS[attempt]);
	}
	return false;
}

function sleep(milliseconds: number): Promise<void> {
	return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

async function openWithRetries(): Promise<BrowserDatabase> {
	if (typeof Worker === 'undefined') throw new Error('Web Workers are unavailable in this environment.');
	if (!('storage' in navigator) || !navigator.storage?.getDirectory) throw new Error('OPFS is unavailable in this browser.');
	if (!(await claimDatabase())) throw new Error(OPEN_ELSEWHERE);

	let lastError: unknown;
	for (let attempt = 0; attempt <= RETRY_DELAYS_MS.length; attempt++) {
		const database = new WorkerDatabase();
		try {
			// A trivial query proves the worker opened the OPFS file.
			await database.select('SELECT 1');
			void protectBrowserStorage();
			return database;
		} catch (error) {
			lastError = error;
			await database.close().catch(() => undefined);
			const retryable =
				isLockedElsewhere(error) || isUnexplainedStorageFailure(error) || attempt < QUICK_RETRIES;
			if (attempt === RETRY_DELAYS_MS.length || !retryable) break;
			await sleep(RETRY_DELAYS_MS[attempt]);
		}
	}

	if (isLockedElsewhere(lastError)) throw new Error(OPEN_ELSEWHERE);
	if (isUnexplainedStorageFailure(lastError)) {
		throw new Error(
			'The browser would not open the local database (it said only "Unknown failure"). ' +
				'Close other onspot tabs and reload this page; if that does not help, restart the browser.'
		);
	}
	throw lastError instanceof Error ? lastError : new Error('Unable to open the local database.');
}

/**
 * OPFS survives refreshes and restarts, but a browser may evict best-effort
 * storage under pressure, so ask for durable storage once the database
 * exists. A browser may decline; Settings keeps export/restore as the
 * explicit backup.
 */
async function protectBrowserStorage(): Promise<void> {
	if (!navigator.storage?.persist) return;
	try {
		if (!(await navigator.storage.persisted())) await navigator.storage.persist();
	} catch {
		// Private browsing and managed browsers can block this.
	}
}
