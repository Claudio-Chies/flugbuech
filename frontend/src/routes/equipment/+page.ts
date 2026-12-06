import {loadApiGliders, type GlidersInfo} from './gliders/api';
import {loadApiReserves, type Reserve} from './reserves/api';

export interface Data extends GlidersInfo {
    readonly reserves: Reserve[];
}

export async function load({fetch}): Promise<Data> {
    const [glidersInfo, reserves] = await Promise.all([
        loadApiGliders(fetch),
        loadApiReserves(fetch),
    ]);
    return {...glidersInfo, reserves};
}
