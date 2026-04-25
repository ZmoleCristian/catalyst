# SPEC_FRONTEND

Vue 3 + TypeScript + Vite + PrimeVue. Packaged into the Rust binary and served by Axum.

## Stack

| Concern | Choice |
|---------|--------|
| Framework | Vue 3 (`<script setup lang="ts">`) |
| Language | TypeScript (required) |
| Build tool | Vite |
| UI library | PrimeVue (Lara preset, remapped to app tokens) |
| Router | Vue Router |
| State | Composition API + reactive refs; Pinia acceptable for cross-page state |
| Styling | Monolithic `tokens.css` + scoped `<style>` in SFCs (see `SPEC_CSS.md`) |
| HTTP | Generated typed API clients (fetch-based) |
| WebSocket | Shared `WsClient` singleton backed by `Relay` protocol (see `SPEC_RELAY.md`) |

NOT used:
- Tailwind (rejected)
- React (rejected)
- HTMX as primary path (rejected; allowed as tactical choice but not default)
- Nuxt (not needed; frontend is packaged-with-backend)
- Materialize (rejected)

## Directory Layout

```
frontend/
├── package.json
├── vite.config.ts
├── scripts/
│   └── governor-plugin.js      (Vite plugin: invokes `blast check` on prebuild/predev)
├── src/
│   ├── main.ts
│   ├── App.vue
│   ├── router.ts
│   ├── styles/
│   │   ├── tokens.css          (design tokens — monolithic, single source of truth)
│   │   └── base.css            (reset + root font-size scaling)
│   ├── plugins/
│   │   └── primevue.ts         (ONLY file allowed to have hex colors; lint-exempt)
│   ├── icons.ts                (icon class registry, lint-exempt)
│   ├── generated/              (Blast emits; regenerable)
│   │   ├── types/
│   │   │   ├── users.ts
│   │   │   ├── orders.ts
│   │   │   └── meltdown.ts     (MeltType enum mirror)
│   │   ├── api/
│   │   │   ├── users.ts
│   │   │   └── orders.ts
│   │   ├── composables/
│   │   │   ├── users.ts        (useUsers, useUser, useCreateUser, ...)
│   │   │   └── orders.ts
│   │   └── ws/
│   │       └── client.ts       (shared WsClient singleton)
│   └── custom/                 (or flat, user-authored)
│       ├── pages/
│       │   ├── UsersIndexPage.vue
│       │   └── UserDetailPage.vue
│       ├── components/
│       └── composables/
└── dist/                       (Vite output — served by Axum, gitignored)
```

## Packaging

Frontend is a sibling directory of the Rust app. Vite builds to `frontend/dist/`. Rust `bootstrap.rs` mounts `dist/` as a static-file service in Axum.

Build pipeline:
1. `blast check` — lints FE source via `Governor` (see `blast/doc/SPEC_GOVERNOR.md`)
2. `vite build` — outputs to `dist/`
3. `cargo build --release` — embeds via `include_dir!` or serves from disk depending on `BUILD_MODE`

Dev mode: `blast run` starts backend + Vite dev server; Axum proxies unmatched routes to Vite's HMR server.

## Three Reconciliation Patterns

All three read state from DB. Frontend NEVER owns canonical state. See `DB > memory > FE` rule.

### 1. Pull at render

```vue
<script setup lang="ts">
import { useUsers } from '@/generated/composables/users';

const { data: users, error, refresh } = useUsers();
</script>
```

Fetches on mount. `data` is reactive; call `refresh()` to re-fetch.

### 2. Interval polling

```vue
<script setup lang="ts">
import { useUsers } from '@/generated/composables/users';

const { data: users, error } = useUsers({ poll: 5000 });   // re-fetch every 5s
</script>
```

Uses `setInterval` under the hood; cleans up on unmount.

### 3. WebSocket live

```vue
<script setup lang="ts">
import { useOrders } from '@/generated/composables/orders';

const { data: orders, error } = useOrders({ live: true, filter: { customer_id: 42 } });
</script>
```

Under the hood:
- Fetch initial via HTTP
- Subscribe via shared `WsClient` to `orders:customer:42`
- On event: either re-fetch (IdOnly payload) or replace cached row (FullPublicRow payload)

FE composable handles reconnect, unsubscribe-on-unmount, and reconciliation against the DB shape. User's Vue component sees a single reactive `data` ref.

## List Endpoint Wire Schema

All generated list endpoints use a fixed query-param format. Non-negotiable; not configurable per-resource.

### Format

```
GET /api/orders?page=1&page_size=25&sort=-created_at&filter[status]=open&filter[customer_id]=42
```

| Parameter | Type | Default | Notes |
|-----------|------|---------|-------|
| `page` | integer ≥ 1 | `1` | 1-indexed |
| `page_size` | integer 1–200 | `25` | Hard max: 200. Requests above 200 are clamped, not rejected. |
| `sort` | `±col` | `+id` | `-col` = descending, `+col` or bare `col` = ascending. Single column only. |
| `filter[col]` | string | (none) | Repeated for multiple filters. Only columns declared in `filtered_by` in the resource state file are accepted; unknown filter keys return `400 Bad Request`. |

### Response envelope

```json
{
    "data": [...],
    "meta": {
        "page": 1,
        "page_size": 25,
        "total": 138,
        "total_pages": 6
    }
}
```

`total` and `total_pages` come from a `COUNT(*)` on the same filtered query. Always present on list responses.

### Validation pipeline

Resource state file `filtered_by: ["status", "customer_id"]` → Blast emits:
- `UserListFilters` struct in Rust (Serde-deserialized from query params; unknown keys rejected at deserialization)
- `UserListFilters` TypeScript type (strongly typed, no `Record<string, unknown>`)
- Rust validator in the generated route handler (validates page, page_size bounds, sort column whitelist)
- TS validator in `frontend/src/generated/api/users.ts` (validates before the fetch call; early client-side error for bad inputs)

The TS validator is codegen'd from the resource state file by Blast's `blast gen all` pass. User does not write it. Edit the resource state file via `blast gen resource` and run `blast gen all` to update both validators in sync.

### Sort column whitelist

Only columns declared in the `Admin` or `Public` variant of the resource state file are sortable. Attempting to sort by an unlisted column returns `400 Bad Request`. Blast emits the whitelist as a constant in the generated route handler.

### Anti-pattern

```ts
// BAD — hand-constructing query params
const url = `/api/orders?page=${page}&sort=${sortField}`;
```

Use `@/generated/api/orders.ts`: `listOrders({ page, page_size, sort, filter })`. It constructs the URL, applies the TS validator, and returns a typed result.

## Generated Composable Shape

For resource state file `orders` with `list`/`get`/`update`/`delete` verbs and WS on `status`:

```ts
// frontend/src/generated/composables/orders.ts (excerpt)

export function useOrders(opts?: UseListOpts<OrderListFilters>) {
    const data = ref<OrderPublic[] | null>(null);
    const error = ref<MeltDownResponse | null>(null);
    // ... fetch + optional polling + optional WS subscription
    return { data, error, refresh };
}

export function useOrder(id: Ref<number>) { /* ... */ }

export function useUpdateOrder() {
    return async (id: number, patch: OrderPatch) => {
        // calls PATCH /api/orders/:id, returns Result-style { data, error }
    };
}

export function useDeleteOrder() { /* ... */ }
```

User doesn't hand-write these. Edit the resource state file via `blast gen resource`, run `blast gen all`, composables regenerate.

## Hand-Written Code

Pages, components, hand-written composables, and custom WS handlers live in `frontend/src/custom/` (or any user-chosen layout) and consume the generated composables.

```vue
<!-- frontend/src/custom/pages/OrdersPage.vue -->
<script setup lang="ts">
import { useOrders } from '@/generated/composables/orders';
import OrderCard from '@/custom/components/OrderCard.vue';

const { data: orders, error } = useOrders({ live: true });
</script>

<template>
    <div class="page">
        <h1>Orders</h1>
        <OrderCard v-for="o in orders ?? []" :key="o.id" :order="o" />
        <p v-if="error">{{ error.error.message }}</p>
    </div>
</template>

<style scoped>
@layer app {
    .page {
        padding: var(--app-space-2xl);
    }
    h1 {
        font-size: var(--app-fs-h1-resp);
        color: var(--p-text-color);
        margin-bottom: var(--app-space-lg);
    }
}
</style>
```

All values from design tokens. No hex, no px, no Tailwind. Lint enforces this.

## PrimeVue Preset

```ts
// frontend/src/plugins/primevue.ts (ONLY file with hex; lint-exempt)
import Aura from '@primevue/themes/aura';
import { definePreset } from '@primevue/themes';

export const PRESET_SEMANTIC = definePreset(Aura, {
    semantic: {
        primary: { 500: '#7c3aed', /* ... */ },
        // maps to app tokens in the app layer
    },
    colorScheme: {
        light: { /* ... */ },
        dark:  { /* ... */ },
    },
});
```

PrimeVue tokens are remapped to the `--app-*` token namespace in `tokens.css`. Result: PrimeVue components and hand-written SFCs use the same visual language; swapping the preset swaps the whole theme.

CSS layer order: `reset, primevue, app` — app styles always win.

## MeltDown Error Consumption

```ts
import { MeltType } from '@/generated/types/meltdown';

const { error } = await api.orders.create(input);
if (error?.error.type === MeltType.UniqueViolation) {
    // handle
}
```

Typed on both sides. No stringly-typed error matching.

## Build-Time Guards

`Governor` (run via `blast check` on prebuild) enforces:
- No inline hex/rgb/rgba/hsl colors (except in `plugins/primevue.ts`)
- No `px` units outside allowed niches (`0.0625rem` for hairline, `@media` for breakpoints)
- No raw `rem` outside `tokens.css`
- No inline `style="..."` attributes
- No `: any` or `@ts-ignore`
- No silent fallbacks (`|| {}`, `?? []`)
- Icon class names confined to `src/icons.ts`
- PrimeVue config imports confined to `src/plugins/primevue.ts`
- LOC limits per SFC / function

See `blast/doc/SPEC_GOVERNOR.md` for full rule list and config.

## Anti-Patterns

**FE owning canonical state:**
```ts
// BAD
const orders = ref<Order[]>([]);
orders.value.push(newOrder);   // local mutation; diverges from DB
```

Always use generated composables. They reconcile from DB.

**Partial WS payloads for state diffs:**
```ts
// BAD
ws.on('order.deleted', ({ id }) => {
    orders.value = orders.value.filter(o => o.id !== id);   // FE infers state
});
```

Generated composables handle this via re-fetch or full-row replacement. Don't hand-wire partial diffs.

**Hand-coding API clients:**
```ts
// BAD
async function fetchUsers() {
    const r = await fetch('/api/users');
    return r.json();   // untyped
}
```

Use `@/generated/api/users.ts`. Types match the resource state file.

**Inline styles:**
```vue
<!-- BAD -->
<div :style="{ color: '#333', padding: '16px' }">
```

Banned by Governor. Use a class + scoped style + tokens.

## Related Specs

- `SPEC_CSS.md` — design token system, scoped styles
- `SPEC_RELAY.md` — WS protocol, shared WsClient
- `SPEC_MELTDOWN.md` — error type + TS enum mirror
- `SPEC_CONFIG.md` — resource state files that drive FE codegen
- `blast/doc/SPEC_GOVERNOR.md` — FE lint enforcement
- `blast/doc/SPEC_CODEGEN.md` — what Blast emits for FE
