// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Renders a sheet of the app's paper once with Paper Shaders and returns it
 * as an image. `PaperTexture.svelte` caches what this renders; the Rune
 * driver's asset script (`drivers/rune/paper-textures.mjs`) calls it in a
 * browser to ship the same sheets.
 */

import {
	ShaderFitOptions,
	ShaderMount,
	emptyPixel,
	getShaderColorFromString,
	getShaderNoiseTexture,
	paperTextureFragmentShader,
	type PaperTextureParams
} from '@paper-design/shaders';
import { PAPER_DEFAULTS } from './paperParams.js';

/** How the rendered canvas is encoded. */
export interface PaperEncoding {
	type: 'image/webp' | 'image/png';
	/** 0 to 1, for lossy types. */
	quality?: number;
}

/** What the app keeps: a WebP close to the shader's output and a fraction of a PNG's size. */
const APP_ENCODING: PaperEncoding = { type: 'image/webp', quality: 0.92 };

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
export async function renderPaper(
	params: PaperTextureParams,
	width: number,
	height: number,
	encoding: PaperEncoding = APP_ENCODING
): Promise<Blob> {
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
			canvas.toBlob(
				(blob) => (blob ? resolve(blob) : reject(new Error('Empty texture'))),
				encoding.type,
				encoding.quality
			)
		);
	} finally {
		mount.dispose();
		host.remove();
	}
}
