<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import {
  generateCodeVerifier,
  generateCodeChallenge,
  generateState,
  storePkceParams,
  retrievePkceParams,
  clearPkceParams,
} from '@/utils/pkce'

const router   = useRouter()
const isLoading = ref(false)
const error     = ref('')

// ── Environment ───────────────────────────────────────────────────────────────

const DJANGO_API_BASE   = import.meta.env.VITE_DJANGO_API_URL ?? '/api/user'
// Redirect URI must be registered in Google Cloud Console
const DEEP_LINK_SCHEME = 'dentalpro://auth/callback'
const REDIRECT_URI      = import.meta.env.VITE_GOOGLE_REDIRECT_URI
  ?? `${window.location.origin}/login`

// ──  Detect Tauri ──────────────────────────────────────────────────────────────
const isTauri = () => typeof (window as any).__TAURI__ !== 'undefined'


//  ── Utility to resolve platform-specific clinet id and redirect uri ──────────
async function getOAuthConfig(){
    if (!isTauri()){
        
        return{
            clientId:import.meta.env.VITE_GOOGLE_CLIENT_ID ?? '',
            redirectUri: REDIRECT_URI//`${window.location.origin}/login`
        }


    }

    const {type }= await import('@tauri-apps/plugin-os')
    const osType= await type()
    if (osType==='ios'){
        return {
            clientId:import.meta.env.VITE_GOOGLE_CLIENT_ID_IOS ?? '',
            redirectUri:DEEP_LINK_SCHEME,
        }
    }
    else if (osType==='android'){
        return{

            clientId:import.meta.env.VITE_GOOGLE_CLIENT_ID_MOBILE ?? '',
            redirectUri:DEEP_LINK_SCHEME,

        }
    }


    return{


            clientId:import.meta.env.VITE_GOOGLE_CLIENT_ID_DESKTOP ?? '',
            redirectUri:DEEP_LINK_SCHEME,
    }


}
// ── Core flow Exchange auth flow with django ninja────────────────────────────
async function exchangeCodeForTokens(code: string,state :string, clientId: string, redirectUri:string){
    isLoading.value=true
    const stored=retrievePkceParams()
    if (!stored){
        error.value='Session expired. Please try signing in again'
        isLoading.value=false
        return
    }

    if (stored.state!==state){
        error.value='Invalid state parameter. Possible CSRF attack. Please retry'
        clearPkceParams()
        isLoading.value=false
        return
    }
    try{
        const res= await fetch(`${DJANGO_API_BASE}/auth/google/pkce`,{
            
            method: 'POST',
            headers: { 'Content-Type':'application/json'},
            body:JSON.stringify({
                client_id:clientId,
                code,
                code_verifier:stored.verifier,
                redirect_uri: redirectUri,


            }),


        })

        if (!res.ok){
            const body= await res.json().catch(()=>({}))
            throw new Error(body?.detail ?? `Server error ${res.status}`)
            
        }
        const data= await  res.json()
        clearPkceParams()
        localStorage.setItem('session_token',data.access_token)
        if (data.refresh_token){
            localStorage.setItem('refresh_token',data.refresh_token)

        }
        router.push('/dashboard')


    }
    catch(err :any){
        error.value=err?.message ?? 'Failed to complete sign-in. Please try again'
    }
    finally{
        isLoading.value=false
        }




}










// ── PKCE Google OAuth ─────────────────────────────────────────────────────────

/**
 * Step 1 – Initiate the PKCE flow.
 * Generates verifier + challenge, stores verifier, then redirects to Google.
 */
async function handleGoogleLogin() {
 // ── Step 1: initiate flow──────────────────────────────────────────
 isLoading.value = true
  error.value = ''
 try{
    const{clientId,redirectUri}=await getOAuthConfig()
    if (!clientId){
        error.value='Google Client ID is not for this platform.'
        isLoading.value=false
        return
    }
    
    const verifier  = await generateCodeVerifier()
    const challenge = await generateCodeChallenge(verifier)
    const state     = generateState()

    storePkceParams(verifier,state)
   // const params= new URLSearchParams

      const params = new URLSearchParams({
        client_id:            clientId,
        redirect_uri:          redirectUri,
        response_type:         'code',
        scope:                 'openid email profile',
        access_type:           'offline',
        prompt:                'select_account',
        code_challenge:        challenge,
        code_challenge_method: 'S256',
        state,
      })
      const authUrl=`https://accounts.google.com/o/oauth2/v2/auth?${params.toString()}`
      if(isTauri()){
            const {openUrl}=await import ('@tauri-apps/plugin-opener')
            await openUrl(authUrl)

      }else{
        window.location.href=authUrl
      }
    }catch(err:any){
        error.value=err?.message ?? 'Authentication failed please try again'
        isLoading.value=false
    }


}

//─── Step 2: Listner callbacks url and deep links────────────────

let unlistenDeepLink:(()=>void) | null=null

async function processDeepLinkUrl(urlStr:string){
    if (!urlStr.startsWith(DEEP_LINK_SCHEME)) return
    const url =new URL(urlStr)
    const code = url.searchParams.get('code')
    const state = url.searchParams.get('state')
    const errParam=url.searchParams.get('error')

    if (errParam){
        error.value=`Google sign-in was cancelled or denied (${errParam})`
        return
    }
    if (code && state){
        const {clientId,redirectUri}=await getOAuthConfig()
        await exchangeCodeForTokens(code,state,clientId,redirectUri)

    }

}


/**
 * Step 2 – Handle the OAuth callback (Google redirects back here).
 * Runs on mount; reads `?code=` and `?state=` from URL, then POSTs
 * the code + verifier to Django Ninja for the actual token exchange.
 */
onMounted(async () => {

    if (isTauri()){
        const {onOpenUrl,getCurrent}= await import ('@tauri-apps/plugin-deep-link')
        // handle deeplink if app was launched via URL
        const initialUrls= await getCurrent()
        if (initialUrls && initialUrls.length >0){
            processDeepLinkUrl(initialUrls[0])

        }
        unlistenDeepLink=await onOpenUrl((urls: any)=>{

        for (const url of urls){
            processDeepLinkUrl(url)
        }
        })

    }else{
        const params = new URLSearchParams(window.location.search)
        const code   = params.get('code')
        const state  = params.get('state')
        const errParam = params.get('error')
        if (errParam){
          error.value=`Google sign-in was cancelled or denied (${errParam})`
          window.history.replaceState({},'','/login')
          return
        }
        if (code && state){
          window.history.replaceState({},'','/login')
          const {clientId,redirectUri}=await getOAuthConfig()
          await  exchangeCodeForTokens(code,state,clientId,redirectUri)

        }


    }

/*  const params = new URLSearchParams(window.location.search)
  const code   = params.get('code')
  const state  = params.get('state')
  const errParam = params.get('error')

  if (errParam) {
    error.value = `Google sign-in was cancelled or denied (${errParam}).`
    window.history.replaceState({}, '', '/login')
    return
  }

  if (!code) return // Normal page load – nothing to do

  isLoading.value = true

  // Clean up URL immediately so a page refresh doesn't re-submit
  window.history.replaceState({}, '', '/login')

  const stored = retrievePkceParams()
  if (!stored) {
    error.value = 'Session expired. Please try signing in again.'
    isLoading.value = false
    return
  }

  // Verify state to prevent CSRF
  if (stored.state !== state) {
    error.value = 'Invalid state parameter. Possible CSRF attack. Please retry.'
    clearPkceParams()
    isLoading.value = false
    return
  }

  try {
    // POST code + verifier to Django Ninja PKCE endpoint
    const res = await fetch(`${DJANGO_API_BASE}/auth/google/pkce`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        client_id:GOOGLE_CLIENT_ID,
        code,
        code_verifier: stored.verifier,
        redirect_uri: REDIRECT_URI,
      }),
    })

    if (!res.ok) {
      const body = await res.json().catch(() => ({}))
      throw new Error(body?.detail ?? `Server error ${res.status}`)
    }

    const data = await res.json()
    clearPkceParams()
    localStorage.setItem('session_token', data.access_token)
    if (data.refresh_token) {
      localStorage.setItem('refresh_token', data.refresh_token)
    }
    router.push('/dashboard')
  } catch (err: any) {
    error.value = err?.message ?? 'Failed to complete sign-in. Please try again.'
  } finally {
    isLoading.value = false
  }*/
})
onUnmounted(()=>{
  if(unlistenDeepLink) unlistenDeepLink

})
</script>

<template>
  <div class="login-root">
    <!-- Animated background blobs -->
    <div class="blob blob-1" />
    <div class="blob blob-2" />
    <div class="blob blob-3" />

    <main class="login-card" role="main">
      <!-- Brand -->
      <div class="brand">
        <div class="brand-icon" aria-hidden="true">
          <svg width="40" height="40" viewBox="0 0 40 40" fill="none" xmlns="http://www.w3.org/2000/svg">
            <rect width="40" height="40" rx="12" fill="url(#grad)" />
            <path d="M20 8C14.477 8 10 12.477 10 18c0 3.73 2.01 6.99 5 8.74V30a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-3.26C27.99 24.99 30 21.73 30 18c0-5.523-4.477-10-10-10Z" fill="white" fill-opacity="0.9"/>
            <defs>
              <linearGradient id="grad" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse">
                <stop stop-color="#6366f1"/>
                <stop offset="1" stop-color="#8b5cf6"/>
              </linearGradient>
            </defs>
          </svg>
        </div>
        <div class="brand-text">
          <h1 class="brand-name">DentalPro</h1>
          <p class="brand-tagline">Practice Management Suite</p>
        </div>
      </div>

      <!-- Headline -->
      <div class="headline">
        <h2 class="headline-title">Welcome back</h2>
        <p class="headline-sub">Sign in to access your dental practice dashboard</p>
      </div>

      <!-- Error -->
      <transition name="fade">
        <div v-if="error" class="error-banner" role="alert">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
            <path d="M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1Zm0 3.5a.75.75 0 0 1 .75.75v3a.75.75 0 0 1-1.5 0v-3A.75.75 0 0 1 8 4.5Zm0 7a1 1 0 1 1 0-2 1 1 0 0 1 0 2Z"/>
          </svg>
          {{ error }}
        </div>
      </transition>

      <!-- Google sign-in button -->
      <button
        id="btn-google-login"
        class="btn-google"
        :class="{ loading: isLoading }"
        :disabled="isLoading"
        :aria-busy="isLoading"
        aria-label="Sign in with Google"
        @click="handleGoogleLogin"
      >
        <span v-if="!isLoading" class="btn-google-inner">
          <svg class="google-icon" width="20" height="20" viewBox="0 0 48 48" aria-hidden="true">
            <path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/>
            <path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/>
            <path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/>
            <path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/>
            <path fill="none" d="M0 0h48v48H0z"/>
          </svg>
          <span>Continue with Google</span>
        </span>
        <span v-else class="btn-spinner" aria-hidden="true" />
      </button>

      <!-- Security indicators -->
      <div class="divider" aria-hidden="true">
        <span class="divider-line" />
        <span class="divider-text">Secure · PKCE protected</span>
        <span class="divider-line" />
      </div>

      <ul class="trust-list" aria-label="Security features">
        <li class="trust-item">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0a8 8 0 1 0 0 16A8 8 0 0 0 8 0Zm3.78 5.78-4.5 4.5a.75.75 0 0 1-1.06 0l-2-2a.75.75 0 1 1 1.06-1.06L6.75 8.69l3.97-3.97a.75.75 0 1 1 1.06 1.06Z"/></svg>
          PKCE S256 flow
        </li>
        <li class="trust-item">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0a8 8 0 1 0 0 16A8 8 0 0 0 8 0Zm3.78 5.78-4.5 4.5a.75.75 0 0 1-1.06 0l-2-2a.75.75 0 1 1 1.06-1.06L6.75 8.69l3.97-3.97a.75.75 0 1 1 1.06 1.06Z"/></svg>
          CSRF state verified
        </li>
        <li class="trust-item">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0a8 8 0 1 0 0 16A8 8 0 0 0 8 0Zm3.78 5.78-4.5 4.5a.75.75 0 0 1-1.06 0l-2-2a.75.75 0 1 1 1.06-1.06L6.75 8.69l3.97-3.97a.75.75 0 1 1 1.06 1.06Z"/></svg>
          HIPAA compliant
        </li>
      </ul>

      <p class="tos-notice">
        By signing in you agree to our
        <a href="/terms" class="tos-link">Terms of Service</a> and
        <a href="/privacy" class="tos-link">Privacy Policy</a>.
      </p>
    </main>
  </div>
</template>

<style scoped>
.login-root {
  min-height: 100dvh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #0a0a12;
  position: relative;
  overflow: hidden;
  font-family: 'Inter', system-ui, -apple-system, sans-serif;
  padding: 1rem;
}

.blob {
  position: absolute;
  border-radius: 50%;
  filter: blur(80px);
  opacity: 0.25;
  animation: float 8s ease-in-out infinite;
}
.blob-1 { width:520px;height:520px;background:radial-gradient(circle,#6366f1,transparent 70%);top:-180px;left:-160px;animation-delay:0s; }
.blob-2 { width:420px;height:420px;background:radial-gradient(circle,#8b5cf6,transparent 70%);bottom:-140px;right:-100px;animation-delay:-3s; }
.blob-3 { width:300px;height:300px;background:radial-gradient(circle,#06b6d4,transparent 70%);top:50%;left:50%;transform:translate(-50%,-50%);animation-delay:-6s; }
@keyframes float { 0%,100%{transform:translateY(0) scale(1)} 50%{transform:translateY(-24px) scale(1.04)} }
.blob-3 { animation-name: float3; }
@keyframes float3 { 0%,100%{transform:translate(-50%,-50%) scale(1)} 50%{transform:translate(-50%,-54%) scale(1.04)} }

.login-card {
  position: relative;
  z-index: 1;
  width: 100%;
  max-width: 440px;
  background: rgba(255,255,255,0.04);
  border: 1px solid rgba(255,255,255,0.08);
  border-radius: 24px;
  padding: 2.5rem 2rem;
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  box-shadow: 0 0 0 1px rgba(255,255,255,0.04) inset, 0 24px 64px rgba(0,0,0,0.5);
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.brand { display:flex;align-items:center;gap:0.875rem; }
.brand-icon { flex-shrink:0;filter:drop-shadow(0 0 12px rgba(99,102,241,0.5)); }
.brand-name { font-size:1.375rem;font-weight:700;color:#f1f5f9;margin:0;letter-spacing:-0.02em; }
.brand-tagline { font-size:0.75rem;color:#64748b;margin:0.125rem 0 0; }

.headline-title { font-size:1.75rem;font-weight:700;color:#f1f5f9;margin:0 0 0.375rem;letter-spacing:-0.03em;line-height:1.2; }
.headline-sub { font-size:0.9rem;color:#64748b;margin:0;line-height:1.5; }

.error-banner {
  display:flex;align-items:center;gap:0.5rem;
  padding:0.75rem 1rem;border-radius:10px;
  background:rgba(239,68,68,0.12);border:1px solid rgba(239,68,68,0.3);
  color:#fca5a5;font-size:0.85rem;line-height:1.4;
}

.btn-google {
  display:flex;align-items:center;justify-content:center;
  width:100%;height:52px;border-radius:12px;
  background:rgba(255,255,255,0.07);border:1px solid rgba(255,255,255,0.14);
  color:#f1f5f9;font-size:0.95rem;font-weight:600;
  cursor:pointer;position:relative;overflow:hidden;
  transition:background 0.2s,border-color 0.2s,transform 0.15s,box-shadow 0.2s;
}
.btn-google::before {
  content:'';position:absolute;inset:0;
  background:linear-gradient(135deg,rgba(255,255,255,0.08),transparent 60%);
  pointer-events:none;
}
.btn-google:hover:not(:disabled) { background:rgba(255,255,255,0.12);border-color:rgba(255,255,255,0.22);transform:translateY(-1px);box-shadow:0 8px 24px rgba(0,0,0,0.3); }
.btn-google:active:not(:disabled) { transform:translateY(0);box-shadow:none; }
.btn-google:disabled { opacity:0.6;cursor:not-allowed; }
.btn-google-inner { display:flex;align-items:center;gap:0.75rem; }
.google-icon { flex-shrink:0; }
.btn-spinner { display:block;width:20px;height:20px;border:2px solid rgba(255,255,255,0.2);border-top-color:#f1f5f9;border-radius:50%;animation:spin 0.7s linear infinite; }
@keyframes spin { to{transform:rotate(360deg)} }

.divider { display:flex;align-items:center;gap:0.75rem; }
.divider-line { flex:1;height:1px;background:rgba(255,255,255,0.08); }
.divider-text { font-size:0.75rem;color:#475569;white-space:nowrap;letter-spacing:0.05em;text-transform:uppercase; }

.trust-list { list-style:none;margin:0;padding:0;display:flex;flex-wrap:wrap;gap:0.5rem 1.25rem;justify-content:center; }
.trust-item { display:flex;align-items:center;gap:0.375rem;font-size:0.78rem;color:#4ade80; }

.tos-notice { font-size:0.75rem;color:#475569;text-align:center;margin:0;line-height:1.6; }
.tos-link { color:#818cf8;text-decoration:none;transition:color 0.15s; }
.tos-link:hover { color:#a5b4fc;text-decoration:underline; }

.fade-enter-active,.fade-leave-active { transition:opacity 0.25s,transform 0.25s; }
.fade-enter-from,.fade-leave-to { opacity:0;transform:translateY(-6px); }

@media (max-width:480px) {
  .login-card { padding:2rem 1.25rem;border-radius:20px; }
  .headline-title { font-size:1.5rem; }
}
</style>
