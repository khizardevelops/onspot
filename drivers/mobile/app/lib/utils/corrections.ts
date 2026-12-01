// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Correction } from '#lib/adapters/db/index.js';

export function isDeletion(correction: Pick<Correction, 'original' | 'replacement'>): boolean {
	return Boolean(correction.original.trim()) && !correction.replacement.trim();
}

export function isInsertion(correction: Pick<Correction, 'original' | 'replacement'>): boolean {
	return !correction.original.trim() && Boolean(correction.replacement.trim());
}
