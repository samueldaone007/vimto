/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Base URL of the Vimto backend HTTP API. Defaults to http://127.0.0.1:8080. */
  readonly VITE_API_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
