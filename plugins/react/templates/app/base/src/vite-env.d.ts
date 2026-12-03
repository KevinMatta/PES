/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Base URL of the backend API; defaults to `/api` (proxy it in development). */
  readonly VITE_API_BASE_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
