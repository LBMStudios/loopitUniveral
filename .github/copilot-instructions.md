# LoopIT - Copilot Instructions

LoopIT is a lightweight, local-first full-stack monolith using **Fastify** + **Angular** + **SQLite** for rapid LLM-assisted development. This guide ensures AI agents understand the architecture, conventions, and workflows.

## Architecture Overview

- **Backend** (`/backend`): Fastify server with TypeBox validation, better-sqlite3 for SQLite
- **Frontend** (`/frontend`): Angular 17+ standalone components, Angular Signals for state
- **Database**: SQLite (synchronous via better-sqlite3); schema in `backend/src/database/schema.sql`
- **Data Flow**: Routes → DB accessors → SQLite. Frontend services consume REST API.

**Key principle**: Backend models are the **single source of truth**. Frontend types must mirror backend exactly.

## Backend Conventions (Fastify + TypeScript)

### Database Access
- **Synchronous design**: SQLite is accessed **synchronously**. Never wrap in promises.
- **Accessor pattern**: Data access logic lives in `database/*-db.ts` files as pure functions.
  - Example: [backend/src/database/products-db.ts](backend/src/database/products-db.ts) exports `findAllProducts()`, `createProduct()`, etc.
- **Type conversion**: SQLite stores booleans as 0/1. Accessor functions normalize: `Boolean(row.value)` on read, `value ? 1 : 0` on write.
- **Access via Fastify decorator**: Routes access database via `app.db` (set in [backend/src/server.ts](backend/src/server.ts#L27)).

### Route Handlers
- **Thin routes**: Route handlers orchestrate, validate, and call DB accessors—no business logic.
- **TypeBox schemas required**: Every route must define schemas for body, params, querystring, and response.
  - Pattern: `Type.Object({ field: Type.String() })`
  - Use `Type.Union()` for enum-like values (e.g., `Moneda: Type.Union([Type.Literal('USD'), Type.Literal('UYU')])`)
  - See [backend/src/models/product.ts](backend/src/models/product.ts) for schema examples.
- **Error handling**: Use Fastify's `reply.code(status).send()` for errors; no floating promises.

### Models
- Define both a creation schema (fields required to create) and a full schema (includes ID).
  - `ProductSchema` for new products; `ProductDB` for retrieved products.
  - Use `Type.Intersect()` to combine: `ProductDB = Type.Intersect([{ IdProducto }, ProductSchema])`.
- Export both `Static<>` types and schema definitions.

## Frontend Conventions (Angular Standalone + Signals)

### Component Structure
- **Standalone only**: All components use `standalone: true`. NgModules forbidden.
- **Feature-based layout**: Components organized in `src/app/features/{entity}/`.
  - List: `*-list.component.ts`
  - Create: `*-create.component.ts`
  - Edit: `*-edit.component.ts`
  - Delete: `*-delete.component.ts`
- **Routing**: Routes use lazy loading with `loadComponent`. See [frontend/src/app/app.routes.ts](frontend/src/app/app.routes.ts).

### State Management with Signals
- Services use `signal()` for state, `computed()` for derived state.
- Pattern:
  ```typescript
  #state = signal({ items: [], loading: false, error: null });
  items = computed(() => this.#state().items);
  ```
- Avoid RxJS subscriptions in templates; use computed signals directly with `@` syntax.
- See [frontend/src/app/services/product.service.ts](frontend/src/app/services/product.service.ts) for reference.

### Type Safety
- Frontend models must **exactly mirror** backend model definitions.
- Models live in `src/app/models/{entity}.ts` and sync with backend [backend/src/models/](backend/src/models/).
- Example: `Product` interface with `IdProducto?`, `NombreProducto`, `Moneda`, `FacturaConIVA`.
- `no any` allowed; strict TypeScript mode enforced.

### Service Pattern
- Services are `@Injectable({ providedIn: 'root' })`.
- Expose signals and computed values, not raw state.
- HTTP calls use `HttpClient` injected via `inject()`.
- API base URL: `http://localhost:3000/api`.

## Common Patterns

### Adding a New CRUD Entity
1. **Backend**:
   - Add schema to [backend/src/database/schema.sql](backend/src/database/schema.sql).
   - Create model in [backend/src/models/](backend/src/models/), defining creation and DB schemas.
   - Create accessor functions in [backend/src/database/{entity}-db.ts](backend/src/database/) (find, create, update, delete).
   - Create routes in [backend/src/routes/{entity}.ts](backend/src/routes/) using TypeBox validation.
   - Register route in [backend/src/server.ts](backend/src/server.ts#L44).

2. **Frontend**:
   - Mirror model in [frontend/src/app/models/{entity}.ts](frontend/src/app/models/).
   - Create service in [frontend/src/app/services/{entity}.service.ts](frontend/src/app/services/).
   - Create components in [frontend/src/app/features/{entity}/](frontend/src/app/features/).
   - Add routes to [frontend/src/app/app.routes.ts](frontend/src/app/app.routes.ts).

## Development Workflow

### Backend
- **Start dev server**: `cd backend && npm run dev` (tsx with --inspect for debugging)
- **Database**: SQLite file at `backend/loopit.db`. Schema auto-initialized on startup.
- **Testing**: No formal test runner configured; validate via HTTP requests.

### Frontend
- **Start dev server**: `cd frontend && ng serve` (default: `http://localhost:4200`)
- **Components**: Use lazy loading; test in browser via routing.
- **CORS**: Backend accepts requests from `http://localhost:4200` only.

### Environment Variables
- **Backend port**: `PORT` env var (defaults to 3000).
- **Frontend API base**: Hardcoded in services (configure if needed).

## Anti-Patterns (Forbidden)

- **Framework leakage**: Business logic must not reference Fastify APIs or Angular decorators beyond necessary.
- **Over-abstraction**: Don't create Repository, UseCase, or other patterns without concrete justification.
- **Over-async**: SQLite is synchronous; don't wrap it in promises.
- **Type divergence**: Frontend models must match backend exactly. No renaming, no DTO transformations.
- **Shared utils dumping**: Keep utilities scoped to features or minimal global helpers.
- **NgModules or RxJS subscriptions in templates**: Use signals with `@` syntax.

## Code Examples

### Backend Route with TypeBox
```typescript
app.post('/products', {
  schema: {
    body: ProductSchema,
    response: { 201: Type.Object({ id: Type.Number() }) },
  },
}, async (request, reply) => {
  const data = request.body as NewProduct;
  const id = productsDb.createProduct(app.db, data);
  reply.code(201);
  return { id };
});
```

### Frontend Service with Signals
```typescript
export class ProductService {
  #state = signal({ products: [], loading: false });
  products = computed(() => this.#state().products);

  loadProducts() {
    this.#state.update(s => ({ ...s, loading: true }));
    this.http.get<Product[]>(`${this.apiBaseUrl}/products`)
      .pipe(tap(p => this.#state.update(s => ({ ...s, products: p, loading: false }))))
      .subscribe();
  }
}
```

## Key Files to Review
- Architecture: [README.md](README.md), [backend/README.md](backend/README.md), [frontend/README.md](frontend/README.md)
- Backend setup: [backend/src/server.ts](backend/src/server.ts), [backend/package.json](backend/package.json)
- Frontend setup: [frontend/src/app/app.config.ts](frontend/src/app/app.config.ts), [frontend/src/app/app.routes.ts](frontend/src/app/app.routes.ts)
- Cursor rules (additional guidelines): [.cursorrules](.cursorrules)
