/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Base URL of the Vimto backend HTTP API. Defaults to http://127.0.0.1:8080. */
  readonly VITE_API_URL?: string;
  /**
   * Hosted web builds only: string 'true' enables HttpOnly cookie sessions
   * (`{}` refresh/logout + credentials include). Ignored in Tauri.
   */
  readonly VITE_WEB_COOKIE_SESSIONS?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
