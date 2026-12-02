/**
 * Small typed route helpers. They replace the Laravel Wayfinder output the
 * PHP backend used to generate, keeping the same call shapes:
 *
 *   books.show(42)                 -> { url: '/books/42', method: 'get' }
 *   books.show.url(42)             -> '/books/42'
 *   books.update.form(42)          -> { action: '/books/42', method: 'put' }
 *   books.index({ query: { q } })  -> { url: '/books?q=...', method: 'get' }
 *
 * Inertia sends real PUT/PATCH/DELETE requests, so `.form()` keeps the real
 * method instead of spoofing it with `_method`.
 */

export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

type QueryValue = string | number | boolean | null | undefined;

export type QueryParams = Record<string, QueryValue | QueryValue[]>;

export type RouteQueryOptions = {
    query?: QueryParams;
    /** Merged over the current page's query string. */
    mergeQuery?: QueryParams;
};

export type RouteDefinition<M extends Method = Method> = {
    url: string;
    method: M;
};

export type RouteFormDefinition<M extends Method = Method> = {
    action: string;
    method: M;
};

type Param = string | number | { id: string | number };

const valueOf = (value: string | number | boolean): string => {
    if (value === true) {
        return '1';
    }

    if (value === false) {
        return '0';
    }

    return value.toString();
};

export function queryParams(options?: RouteQueryOptions): string {
    if (!options || (!options.query && !options.mergeQuery)) {
        return '';
    }

    const params = new URLSearchParams(
        options.mergeQuery && typeof window !== 'undefined'
            ? window.location.search
            : '',
    );
    const query = options.query ?? options.mergeQuery ?? {};

    for (const [key, value] of Object.entries(query)) {
        params.delete(key);
        params.delete(`${key}[]`);

        if (Array.isArray(value)) {
            value
                .filter((v): v is string | number | boolean => v != null)
                .forEach((v) => params.append(`${key}[]`, valueOf(v)));
        } else if (value !== null && value !== undefined) {
            params.set(key, valueOf(value));
        }
    }

    const search = params.toString();

    return search === '' ? '' : `?${search}`;
}

const segment = (param: Param): string =>
    encodeURIComponent(
        typeof param === 'object' ? String(param.id) : String(param),
    );

type Route<M extends Method, Args extends Param[]> = {
    (...args: [...Args, RouteQueryOptions?]): RouteDefinition<M>;
    url: (...args: [...Args, RouteQueryOptions?]) => string;
    form: (...args: [...Args, RouteQueryOptions?]) => RouteFormDefinition<M>;
    definition: { method: M; url: string };
};

/**
 * Define a route. `path` uses `{name}` placeholders, filled in order from
 * the call's arguments.
 */
export function route<M extends Method, Args extends Param[] = []>(
    method: M,
    path: string,
): Route<M, Args> {
    const build = (args: unknown[]): string => {
        const params = [...args];
        let options: RouteQueryOptions | undefined;
        const placeholders = path.match(/\{[^}]+\}/g) ?? [];

        if (
            params.length > placeholders.length &&
            typeof params[params.length - 1] === 'object'
        ) {
            options = params.pop() as RouteQueryOptions;
        }

        let index = 0;
        const url = path.replace(/\{[^}]+\}/g, () => {
            const param = params[index++] as Param | undefined;

            if (param === undefined) {
                throw new Error(`Missing route parameter for ${path}`);
            }

            return segment(param);
        });

        return url + queryParams(options);
    };

    const fn = ((...args: unknown[]) => ({
        url: build(args),
        method,
    })) as unknown as Route<M, Args>;

    fn.url = (...args: unknown[]) => build(args);
    fn.form = (...args: unknown[]) => ({ action: build(args), method });
    fn.definition = { method, url: path };

    return fn;
}
