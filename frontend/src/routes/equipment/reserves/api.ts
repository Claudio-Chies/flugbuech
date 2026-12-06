import {error} from '@sveltejs/kit';
import {z} from 'zod';

import type {SvelteKitFetch} from '#lib';
import {extractResponseError} from '#lib/api.ts';
import {SCHEMA_API_MAINTENANCE_ENTRY, type MaintenanceEntry} from '#lib/equipment.ts';
import {AuthenticationError, ensureClientOrServerErrorCode} from '#lib/errors.ts';

const SCHEMA_API_RESERVE = z.object({
    id: z.number(),
    manufacturer: z.string(),
    model: z.string(),
    serialNumber: z.string().optional(),
    harness: z.string().optional(),
    since: z.string().optional(),
    until: z.string().optional(),
    comment: z.string().optional(),
    repackIntervalMonths: z.number().optional(),
    lastRepack: z.string().optional(),
});

export type Reserve = z.infer<typeof SCHEMA_API_RESERVE>;

const SCHEMA_API_RESERVES_RESPONSE = z.object({
    reserves: z.array(SCHEMA_API_RESERVE),
});

const SCHEMA_API_RESERVE_DETAILS_RESPONSE = z.object({
    reserve: SCHEMA_API_RESERVE,
    repacks: z.array(SCHEMA_API_MAINTENANCE_ENTRY),
});

export interface ReserveDetails {
    readonly reserve: Reserve;
    readonly repacks: MaintenanceEntry[];
}

/**
 * Load reserves from API.
 */
export async function loadApiReserves(fetch: SvelteKitFetch): Promise<Reserve[]> {
    const res = await fetch('/api/v1/reserves');
    switch (res.status) {
        case 200:
            return SCHEMA_API_RESERVES_RESPONSE.parse(await res.json()).reserves;
        case 401:
            throw AuthenticationError.redirectToLogin(`/equipment/`);
        default: {
            throw error(
                ensureClientOrServerErrorCode(res.status),
                `Could not fetch reserves from API: ${await extractResponseError(res)}`,
            );
        }
    }
}

/**
 * Load a single reserve (including its repacks) from API.
 */
export async function loadApiReserve(fetch: SvelteKitFetch, id: number): Promise<ReserveDetails> {
    const res = await fetch(`/api/v1/reserves/${id}`);
    switch (res.status) {
        case 200:
            return SCHEMA_API_RESERVE_DETAILS_RESPONSE.parse(await res.json());
        case 401:
            throw AuthenticationError.redirectToLogin(`/equipment/reserves/${id}/`);
        default: {
            throw error(
                ensureClientOrServerErrorCode(res.status),
                `Could not fetch reserve from API: ${await extractResponseError(res)}`,
            );
        }
    }
}
