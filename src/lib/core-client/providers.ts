// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The driver's door to the core's wording of provider failures. Engines that
 * call a provider from the webview themselves (cloud speech-to-text) word a
 * refusal the way the core words its own LLM requests: the provider's
 * message, never its raw JSON body.
 */

import { getCoreClient } from './client.js';
import type { FailureMessageRequest, FailureMessageResponse } from './types.gen';

/**
 * The learner-facing message for a refused cloud request.
 *
 * @param service What failed, as the learner knows it ("Groq speech-to-text").
 * @param status The response's HTTP status.
 * @param body The response's body, as the provider sent it.
 * @returns The core's message; without the core, the service and status only.
 */
export async function providerFailureMessage(service: string, status: number, body: string): Promise<string> {
	const request: FailureMessageRequest = { service, status, body };
	try {
		const client = await getCoreClient();
		const response = await client.command<FailureMessageResponse>('providers.failure_message', request);
		return response.message;
	} catch (error) {
		console.warn('[providers] the core could not word a provider failure', error);
		return `${service} request failed (HTTP ${status})`;
	}
}
