import {error, redirect} from '@sveltejs/kit';

// Dynamic URL, don't prerender
export const prerender = false;

// Legacy URL, moved to /equipment/gliders/<id>/edit/
export function load({params}): never {
    if (!/^\d+$/u.test(params.id)) {
        error(404, 'Not found');
    }
    redirect(308, `/equipment/gliders/${params.id}/edit/`);
}
