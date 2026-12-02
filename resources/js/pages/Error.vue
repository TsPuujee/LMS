<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

const props = defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();

const title = computed(() => {
    switch (props.error.status) {
        case 403:
            return 'Хандах эрхгүй';
        case 404:
            return 'Хуудас олдсонгүй';
        case 419:
            return 'Хуудасны хугацаа дууссан';
        case 429:
            return 'Хэт олон хүсэлт';
        case 503:
            return 'Үйлчилгээ түр зогссон';
        default:
            return props.error.status >= 500
                ? 'Серверийн алдаа'
                : props.error.message;
    }
});
</script>

<template>
    <Head :title="title" />

    <div
        class="flex min-h-screen flex-col items-center justify-center gap-6 bg-background px-6 text-foreground"
    >
        <main class="flex items-center gap-4 text-muted-foreground">
            <span
                class="border-r border-border pr-4 text-lg font-medium text-foreground"
            >
                {{ error.status }}
            </span>
            <p class="text-sm">{{ title }}</p>
        </main>
        <Link href="/" class="text-sm underline underline-offset-4">
            Нүүр хуудас руу буцах
        </Link>
    </div>
</template>
