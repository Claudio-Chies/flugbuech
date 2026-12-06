import {z} from 'zod';

import {loadApiGlider, type Glider} from '../../api';

// Dynamic URL, don't prerender
export const prerender = false;

export interface Data {
    readonly glider: Glider;
}

export async function load({fetch, params}): Promise<Data> {
    const id = z.coerce.number().parse(params.id);
    const {glider} = await loadApiGlider(fetch, id);
    return {glider};
}
