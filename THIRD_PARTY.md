# Template provenance

Base: https://github.com/leptos-rs/start-axum
License: Unlicense (retained in LICENSE).
The exact upstream revision is recorded in TEMPLATE_SOURCE.txt.

This application adapts the Leptos/Axum starter into request-rendered Leptos
components and Axum form handlers. It does not use Leptodon or claim that the
upstream starter includes RBAC. User, role, menu, session, and permission modules
were added locally. The current storage layer uses PostgreSQL with a connection
pool; the earlier SQLite iteration is no longer used.

Rendering is server-side (SSR), with normal HTML forms and redirects. A small
local JavaScript file handles submit feedback and the mobile navigation. There
is no React/TypeScript frontend or WASM hydration requirement in this starter.
Leptos components remain Rust and can be migrated to hydrated components later.


## SweetAlert2

The ticket forms use SweetAlert2 11.26.25. The original browser assets and MIT
license are in public/vendor/sweetalert2. Source: https://github.com/sweetalert2/sweetalert2.
