import {redirect} from '@sveltejs/kit';

// Legacy URL, moved to /equipment/gliders/add/
export function load(): never {
    redirect(308, '/equipment/gliders/add/');
}
