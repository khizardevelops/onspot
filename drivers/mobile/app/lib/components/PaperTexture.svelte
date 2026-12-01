<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts" module>
	import {
		ShaderFitOptions,
		ShaderMount,
		emptyPixel,
		getShaderColorFromString,
		getShaderNoiseTexture,
		paperTextureFragmentShader,
		type PaperTextureParams
	} from '@paper-design/shaders';
	import { createStore, get as getEntry, set as setEntry } from 'idb-keyval';

	/** Paper Shaders' own "Default" preset (from `@paper-design/shaders-react`). */
	export const PAPER_DEFAULTS: Required<Omit<PaperTextureParams, 'image' | 'speed' | 'frame'>> = {
		fit: 'contain',
		scale: 0.9,
		rotation: 0,
		originX: 0.5,
		originY: 0.5,
		offsetX: 0,
		offsetY: 0,
		worldWidth: 0,
		worldHeight: 0,
		colorBack: '#d3d2ab',
		colorPaper: '#ffffff',
		colorShadow: '#cccccc',
		blending: 1,
		distortion: 0.75,
		clip: false,
		angle: 300,
		seed: 4,
		roughness: 0.4,
		roughnessSize: 0.5,
		roughnessRows: 0,
		fiber: 0.4,
		fiberSize: 0.5,
		folds: 0.5,
		foldSizeX: 1,
		foldSizeY: 1,
		foldOffsetX: 0,
		foldOffsetY: 0,
		wrinkles: 1,
		wrinkleSize: 0.65,
		crumples: 0,
		crumpleCount: 6,
		drops: 0.4
	};

	/**
	 * Rendered textures, kept in IndexedDB. The Cache API was used first, but
	 * it only takes http(s) URLs: in the desktop app (`tauri://`) every `put`
	 * was rejected, so each launch and each larger window rendered again.
	 * Bump the database name when the rendering changes so stale textures are
	 * not reused.
	 */
	const TEXTURE_DATABASE = 'onspot-paper-v2';
	const TEXTURE_TABLE = 'textures';
	/** The Cache API store of earlier versions; deleted once, best effort. */
	const RETIRED_CACHE_NAME = 'onspot-paper-v1';

	let textureStore: ReturnType<typeof createStore> | null = null;
	function textures(): ReturnType<typeof createStore> | null {
		if (typeof indexedDB === 'undefined') return null;
		textureStore ??= createStore(TEXTURE_DATABASE, TEXTURE_TABLE);
		return textureStore;
	}

	let retiredCacheDeleted = false;
	function deleteRetiredCache(): void {
		if (retiredCacheDeleted || typeof caches === 'undefined') return;
		retiredCacheDeleted = true;
		caches.delete(RETIRED_CACHE_NAME).catch(() => {
			// Not every origin may use the Cache API (`tauri://` cannot); nothing was stored there.
		});
	}
	/** Textures render at a size rounded up to this step, so small resizes reuse them. */
	const SIZE_STEP = 256;

	/**
	 * What Paper's React wrapper does before mounting: images must be decoded,
	 * and small ones get a 1024px layout size (the shader samples by it).
	 */
	async function prepare(image: HTMLImageElement): Promise<HTMLImageElement> {
		await image.decode();
		if (image.naturalWidth > 0 && image.naturalWidth < 1024 && image.naturalHeight < 1024) {
			const aspect = image.naturalWidth / image.naturalHeight;
			image.width = Math.round(aspect > 1 ? 1024 * aspect : 1024);
			image.height = Math.round(aspect > 1 ? 1024 : 1024 / aspect);
		}
		return image;
	}

	let images: Promise<{ noise: HTMLImageElement; blank: HTMLImageElement }> | null = null;
	function sourceImages() {
		images ??= (async () => {
			const noise = getShaderNoiseTexture();
			if (!noise) throw new Error('No window');
			const blank = new Image();
			blank.src = emptyPixel;
			const [a, b] = await Promise.all([prepare(noise), prepare(blank)]);
			return { noise: a, blank: b };
		})();
		return images;
	}

	/** Same params → uniforms mapping as Paper's React wrapper. */
	function uniforms(input: PaperTextureParams, noise: HTMLImageElement, blank: HTMLImageElement) {
		const p = { ...PAPER_DEFAULTS, ...input };
		return {
			// No source image: bind Paper's empty pixel, as the React wrapper does.
			u_image: blank,
			u_isImage: false,
			u_colorBack: getShaderColorFromString(p.colorBack),
			u_colorPaper: getShaderColorFromString(p.colorPaper),
			u_colorShadow: getShaderColorFromString(p.colorShadow),
			u_blending: p.blending,
			u_distortion: p.distortion,
			u_clip: p.clip,
			u_angle: p.angle,
			u_seed: p.seed,
			u_roughness: p.roughness,
			u_roughnessSize: p.roughnessSize,
			u_roughnessRows: p.roughnessRows,
			u_fiber: p.fiber,
			u_fiberSize: p.fiberSize,
			u_folds: p.folds,
			u_foldSizeX: p.foldSizeX,
			u_foldSizeY: p.foldSizeY,
			u_foldOffsetX: p.foldOffsetX,
			u_foldOffsetY: p.foldOffsetY,
			u_wrinkles: p.wrinkles,
			u_wrinkleSize: p.wrinkleSize,
			u_crumples: p.crumples,
			u_crumpleCount: p.crumpleCount,
			u_drops: p.drops,
			u_noiseTexture: noise,
			u_fit: ShaderFitOptions[p.fit],
			u_scale: p.scale,
			u_rotation: p.rotation,
			u_offsetX: p.offsetX,
			u_offsetY: p.offsetY,
			u_originX: p.originX,
			u_originY: p.originY,
			...worldSizeUniforms(p.worldWidth, p.worldHeight)
		};
	}

	/**
	 * The world size, only when one is set. At 0 (the default) the vertex
	 * shader falls back to the canvas size, GL drops the unused uniforms, and
	 * setting them anyway logged "Uniform location … not found" on every render.
	 */
	function worldSizeUniforms(worldWidth: number, worldHeight: number): Record<string, number> {
		const hasWorldSize = worldWidth > 0 || worldHeight > 0;
		return hasWorldSize ? { u_worldWidth: worldWidth, u_worldHeight: worldHeight } : {};
	}

	const nextFrame = () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));

	/**
	 * Renders the paper once with Paper's ShaderMount, snapshots the canvas and
	 * disposes the WebGL context. The texture is static, so a plain image costs
	 * nothing afterwards: no live GL context and no re-render on resize.
	 */
	async function renderTexture(params: PaperTextureParams, width: number, height: number): Promise<Blob> {
		const { noise, blank } = await sourceImages();
		const host = document.createElement('div');
		host.setAttribute('aria-hidden', 'true');
		host.style.cssText = `position:fixed;left:0;top:0;width:${width}px;height:${height}px;opacity:0;pointer-events:none;z-index:-1;`;
		document.body.appendChild(host);
		const mount = new ShaderMount(
			host,
			paperTextureFragmentShader,
			uniforms(params, noise, blank),
			{ preserveDrawingBuffer: true },
			0,
			0,
			// The screen's own density; Paper's default forces 2x even on 1x screens.
			1
		);
		try {
			const canvas = host.querySelector('canvas');
			if (!canvas) throw new Error('Paper shader created no canvas');
			// Speed 0 renders once, after the first resize observation.
			for (let i = 0; i < 60 && canvas.width === 0; i++) await nextFrame();
			await nextFrame();
			await nextFrame();
			return await new Promise<Blob>((resolve, reject) =>
				canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('Empty texture'))), 'image/webp', 0.92)
			);
		} finally {
			mount.dispose();
			host.remove();
		}
	}

	/*
	 * A first launch needs up to four renders (page and key, in both
	 * appearances). Started together they each held a WebGL context and a
	 * synchronous read-back at once, which froze the main thread on slow or
	 * software GPUs. Renders now run one at a time, and prewarms of the other
	 * appearance wait for idle time behind the visible ones.
	 */
	let renderChain: Promise<unknown> = Promise.resolve();
	function queueRender<T>(job: () => Promise<T>): Promise<T> {
		const run = renderChain.then(job, job);
		renderChain = run.catch(() => undefined);
		return run;
	}

	const whenIdle = () =>
		new Promise<void>((resolve) => {
			if (typeof requestIdleCallback === 'function') requestIdleCallback(() => resolve(), { timeout: 3000 });
			else setTimeout(resolve, 300);
		});

	const inMemory = new Map<string, Promise<string>>();

	/** A texture saved earlier, or null when there is none or storage is unavailable. */
	async function savedTexture(key: string): Promise<Blob | null> {
		const store = textures();
		if (!store) return null;
		try {
			const saved = await getEntry<Blob>(key, store);
			return saved instanceof Blob ? saved : null;
		} catch (error) {
			console.warn('[paper] could not read a saved texture', error);
			return null;
		}
	}

	/** Saves a texture for later launches; a failure only means rendering it again next time. */
	async function saveTexture(key: string, texture: Blob): Promise<void> {
		const store = textures();
		if (!store) return;
		try {
			await setEntry(key, texture, store);
		} catch (error) {
			console.warn('[paper] could not save the texture', error);
		}
	}

	/** Object URL of the texture: from memory, IndexedDB, or one fresh render. */
	function textureUrl(params: PaperTextureParams, width: number, height: number, prewarm = false): Promise<string> {
		const w = Math.max(SIZE_STEP, Math.ceil(width / SIZE_STEP) * SIZE_STEP);
		const h = Math.max(SIZE_STEP, Math.ceil(height / SIZE_STEP) * SIZE_STEP);
		const key = `${w}x${h}@${window.devicePixelRatio || 1}/${JSON.stringify(params)}`;
		let url = inMemory.get(key);
		if (!url) {
			url = (async () => {
				deleteRetiredCache();
				const saved = await savedTexture(key);
				if (saved) return URL.createObjectURL(saved);

				if (prewarm) await whenIdle();
				const rendered = await queueRender(() => renderTexture(params, w, h));
				void saveTexture(key, rendered);
				return URL.createObjectURL(rendered);
			})();
			url.catch(() => inMemory.delete(key));
			inMemory.set(key, url);
		}
		return url;
	}
</script>

<script lang="ts">
	import { onMount } from 'svelte';

	interface Props {
		params?: PaperTextureParams;
		/**
		 * Other paper variants this surface may need shortly (for example the
		 * opposite appearance). They are prepared while the current sheet is
		 * visible, so changing appearance never exposes an untextured page.
		 */
		preloadParams?: readonly PaperTextureParams[];
		class?: string;
		/**
		 * CSS custom property on `<html>` that receives the texture as `url(...)`, so
		 * other surfaces can reuse the same sheet (see `.paper-surface`).
		 */
		publishAs?: string;
	}

	let { params = {}, preloadParams = [], class: className = '', publishAs }: Props = $props();

	let host: HTMLDivElement;
	let url = $state<string | null>(null);
	let size = $state({ width: 0, height: 0 });

	/**
	 * The size a texture must cover: the surface, but at least the whole screen
	 * (in the same CSS pixels), so maximising the window never renders a new one.
	 * It renders on the GPU and is read back on the main thread, which froze the
	 * desktop app for 0.5–0.9 s on each maximise (2026-11-21).
	 */
	function coveredSize(rect: DOMRect): { width: number; height: number } {
		// A phone or tablet turns: its screen's width and height swap, and the
		// landscape page needed a wider texture than portrait had, rendered mid-
		// rotation (a 358 ms frame on a phone). There the texture covers the long
		// side both ways, so turning the device reuses it.
		const turns = matchMedia('(pointer: coarse)').matches;
		const longSide = Math.max(screen.width, screen.height);
		const screenWidth = turns ? longSide : screen.width;
		const screenHeight = turns ? longSide : screen.height;
		return {
			width: Math.max(rect.width, screenWidth),
			height: Math.max(rect.height, screenHeight)
		};
	}

	onMount(() => {
		const measure = () => {
			const needed = coveredSize(host.getBoundingClientRect());
			// Only grow: a smaller window keeps using the larger texture.
			if (needed.width > size.width || needed.height > size.height) {
				size = { width: Math.max(needed.width, size.width), height: Math.max(needed.height, size.height) };
			}
		};
		let timer: ReturnType<typeof setTimeout> | undefined;
		const observer = new ResizeObserver(() => {
			clearTimeout(timer);
			timer = setTimeout(measure, 300);
		});
		observer.observe(host);
		measure();
		return () => {
			observer.disconnect();
			clearTimeout(timer);
		};
	});

	$effect(() => {
		const { width, height } = size;
		const current = params;
		if (!width || !height) return;
		let cancelled = false;
		// Keep the current sheet visible until its replacement is ready. Clearing
		// `url` here used to reveal bare colour for the 800ms idle delay on every
		// light/dark switch.
		textureUrl(current, width, height)
			.then((next) => {
				if (!cancelled) url = next;
			})
			.catch((error) => console.warn('[paper] texture unavailable', error));

		// Build both appearance variants up front. This is deliberately fire-and-
		// forget: a prewarm must never delay the visible sheet.
		for (const alternate of preloadParams) {
			if (alternate !== current) {
				void textureUrl(alternate, width, height, true).catch((error) =>
					console.warn('[paper] texture prewarm unavailable', error)
				);
			}
		}
		return () => {
			cancelled = true;
		};
	});

	$effect(() => {
		if (!publishAs) return;
		const root = document.documentElement.style;
		if (url) root.setProperty(publishAs, `url("${url}")`);
		else root.removeProperty(publishAs);
		return () => root.removeProperty(publishAs);
	});

</script>

<div
	bind:this={host}
	class="paper-texture {className}"
	class:ready={url !== null}
	style:background-image={url ? `url("${url}")` : undefined}
	aria-hidden="true"
></div>

<style>
	.paper-texture {
		background-size: cover;
		background-position: center;
		opacity: 0;
		transition: opacity 500ms ease;
	}
	.paper-texture.ready {
		opacity: 1;
	}
	@media (prefers-reduced-motion: reduce) {
		.paper-texture {
			transition-duration: 1ms;
		}
	}
</style>
