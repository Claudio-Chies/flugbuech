import {z} from 'zod';

import {loadApiGlider, type GliderDetails} from '../api';

// Dynamic URL, don't prerender
export const prerender = false;

export type Data = GliderDetails;

export async function load({fetch, params}): Promise<Data> {
    const id = z.coerce.number().parse(params.id);
    return await loadApiGlider(fetch, id);
}
