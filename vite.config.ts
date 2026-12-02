import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

const vitePort = process.env.VITE_PORT ?? '5173';

export default defineConfig({
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.ts'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        tailwindcss(),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
    ]),
    server: {
        host: 'localhost',
        port: Number(vitePort),
        strictPort: true,
        watch: {
            // The app writes to storage/ and Cargo to target/: neither is a
            // change to the frontend.
            ignored: [
                '**/storage/**',
                '**/target/**',
                '**/.agents/**',
                '**/.claude/**',
            ],
        },
    },
    lint: {
        ignorePatterns: [
            'node_modules/**',
            'target/**',
            'storage/**',
            'public/**',
            'bootstrap/ssr/**',
            'tailwind.config.js',
            'resources/js/components/ui/*',
        ],
        options: {
            denyWarnings: true,
            typeAware: true,
        },
    },
    fmt: {
        printWidth: 80,
        tabWidth: 4,
        singleQuote: true,
        semi: true,
        singleAttributePerLine: false,
        htmlWhitespaceSensitivity: 'css',
        ignorePatterns: [
            '**/*.md',
            '.agents/**',
            '.github/**',
            'resources/js/components/ui/*',
            'resources/views/**',
            'target/**',
        ],
        sortTailwindcss: {
            functions: ['clsx', 'cn', 'cva'],
            stylesheet: 'resources/css/app.css',
        },
    },
});
