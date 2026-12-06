import {z} from 'zod';

import {loadApiReserve, type Reserve} from '../../api';

// Dynamic URL, don't prerender
export const prerender = false;

export interface Data {
    readonly reserve: Reserve;
}

export async function load({fetch, params}): Promise<Data> {
    const id = z.coerce.number().parse(params.id);
    const {reserve} = await loadApiReserve(fetch, id);
    return {reserve};
}
