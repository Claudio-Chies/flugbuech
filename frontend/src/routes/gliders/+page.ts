import {redirect} from '@sveltejs/kit';

// Legacy URL, moved to /equipment/
export function load(): never {
    redirect(308, '/equipment/');
}
