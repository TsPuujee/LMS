import { route } from '@/lib/route-helpers';

type Id = [id: number | string | { id: number | string }];

// --- Pages ------------------------------------------------------------------

export const home = route('get', '/');
export const dashboard = route('get', '/dashboard');

// --- Authentication -----------------------------------------------------------

export const login = Object.assign(route('get', '/login'), {
    store: route('post', '/login'),
});
export const logout = route('post', '/logout');

export const password = {
    request: route('get', '/forgot-password'),
    email: route('post', '/forgot-password'),
    reset: route<'get', [token: string]>('get', '/reset-password/{token}'),
    update: route('post', '/reset-password'),
};

// --- Settings -------------------------------------------------------------------

export const profile = {
    edit: route('get', '/settings/profile'),
    update: route('patch', '/settings/profile'),
    destroy: route('delete', '/settings/profile'),
};

export const security = {
    edit: route('get', '/settings/security'),
    update: route('put', '/settings/password'),
};

export const appearance = {
    edit: route('get', '/settings/appearance'),
};

// --- Library ------------------------------------------------------------------------

export const categories = {
    index: route('get', '/categories'),
    store: route('post', '/categories'),
    update: route<'put', Id>('put', '/categories/{category}'),
    destroy: route<'delete', Id>('delete', '/categories/{category}'),
};

export const books = {
    index: route('get', '/books'),
    create: route('get', '/books/create'),
    store: route('post', '/books'),
    show: route<'get', Id>('get', '/books/{book}'),
    edit: route<'get', Id>('get', '/books/{book}/edit'),
    update: route<'put', Id>('put', '/books/{book}'),
    destroy: route<'delete', Id>('delete', '/books/{book}'),
};

export const copies = {
    store: route<'post', Id>('post', '/books/{book}/copies'),
    update: route<'put', Id>('put', '/copies/{book_copy}'),
    destroy: route<'delete', Id>('delete', '/copies/{book_copy}'),
};

export const members = {
    index: route('get', '/members'),
    create: route('get', '/members/create'),
    store: route('post', '/members'),
    show: route<'get', Id>('get', '/members/{member}'),
    edit: route<'get', Id>('get', '/members/{member}/edit'),
    update: route<'put', Id>('put', '/members/{member}'),
    destroy: route<'delete', Id>('delete', '/members/{member}'),
};

export const loans = {
    index: route('get', '/loans'),
    history: route('get', '/loans/history'),
    create: route('get', '/loans/create'),
    store: route('post', '/loans'),
    returnCopy: route<'post', Id>('post', '/loans/{loan}/return'),
    renew: route<'post', Id>('post', '/loans/{loan}/renew'),
};

export const lookup = {
    members: route('get', '/lookup/members'),
    copies: route('get', '/lookup/copies'),
};
