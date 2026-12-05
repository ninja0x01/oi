# Generated OI API client

The client uses `openapi-fetch` with types generated from the Rust identity routes. It works against the Rust API origin and leaves credential storage to the caller. The web login bridge calls it on the server and still validates the returned credentials before setting cookies.

```powershell
npm run generate --workspace @oi/api-client
npm run check:generated --workspace @oi/api-client
npm run typecheck --workspace @oi/api-client
```

Generation runs the Rust contract export directly. It requires the locked Rust dependencies and works without a database or running server. Commit regenerated types with each contract change.
