import {z} from 'zod';

import {loadApiReserve, type ReserveDetails} from '../api';

// Dynamic URL, don't prerender
export const prerender = false;

export type Data = ReserveDetails;

export async function load({fetch, params}): Promise<Data> {
    const id = z.coerce.number().parse(params.id);
    return await loadApiReserve(fetch, id);
}
