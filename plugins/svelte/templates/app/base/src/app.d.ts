/// <reference types="vite/client" />

declare global {
  interface ImportMetaEnv {
    /** Base URL of the backend API; defaults to `/api` (proxy it in development). */
    readonly VITE_API_BASE_URL?: string;
  }

  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    // interface PageState {}
    // interface Platform {}
  }
}

export {};
