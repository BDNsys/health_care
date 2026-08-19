/**
 * PKCE (Proof Key for Code Exchange) utilities.
 *
 * Used for the Google OAuth 2.0 authorization code flow with PKCE.
 * No client_secret is needed — the backend verifies using the code_verifier.
 *
 * Spec: https://datatracker.ietf.org/doc/html/rfc7636
 */

/** Generate a cryptographically random code_verifier (43–128 chars, URL-safe). */
export async function generateCodeVerifier(): Promise<string> {
  const array = new Uint8Array(48)
  crypto.getRandomValues(array)
  return base64URLEncode(array)
}

/** Derive the code_challenge from a code_verifier using S256. */
export async function generateCodeChallenge(verifier: string): Promise<string> {
  const encoder = new TextEncoder()
  const data = encoder.encode(verifier)
  const digest = await crypto.subtle.digest('SHA-256', data)
  return base64URLEncode(new Uint8Array(digest))
}

/** Generate a cryptographically random state parameter (CSRF protection). */
export function generateState(): string {
  const array = new Uint8Array(16)
  crypto.getRandomValues(array)
  return base64URLEncode(array)
}

// ── PKCE storage (sessionStorage – cleared on tab close) ──────────────────────

const KEY_VERIFIER = 'pkce_code_verifier'
const KEY_STATE    = 'pkce_state'

export function storePkceParams(verifier: string, state: string): void {
  sessionStorage.setItem(KEY_VERIFIER, verifier)
  sessionStorage.setItem(KEY_STATE, state)
}

export function retrievePkceParams(): { verifier: string; state: string } | null {
  const verifier = sessionStorage.getItem(KEY_VERIFIER)
  const state    = sessionStorage.getItem(KEY_STATE)
  if (!verifier || !state) return null
  return { verifier, state }
}

export function clearPkceParams(): void {
  sessionStorage.removeItem(KEY_VERIFIER)
  sessionStorage.removeItem(KEY_STATE)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

function base64URLEncode(buffer: Uint8Array): string {
  return btoa(String.fromCharCode(...buffer))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=/g, '')
}
