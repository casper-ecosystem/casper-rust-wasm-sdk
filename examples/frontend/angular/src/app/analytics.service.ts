import { DOCUMENT, isPlatformBrowser } from '@angular/common';
import { DestroyRef, inject, Injectable, PLATFORM_ID } from '@angular/core';
import { NavigationEnd, Router } from '@angular/router';
import { filter } from 'rxjs/operators';

export type AnalyticsParams = Record<string, string | number | boolean>;

declare global {
  interface Window {
    dataLayer: unknown[];
    gtag?: (...args: unknown[]) => void;
  }
}

const GA_MEASUREMENT_ID = 'G-3XZ8K11WSK';
const GA_HOST = 'casper-webclient.interchouette.net';
const CONSENT_STORAGE_KEY = 'casper-webclient.analytics.consent';
const GTAG_SRC = `https://www.googletagmanager.com/gtag/js?id=${GA_MEASUREMENT_ID}`;
const CONSENT_DENIED = {
  analytics_storage: 'denied',
  ad_storage: 'denied',
  ad_user_data: 'denied',
  ad_personalization: 'denied',
  wait_for_update: 500,
} as const;
const ALLOWED_PARAMS = new Set([
  'action',
  'kind',
  'chain_name',
  'page_path',
  'page_title',
]);
const SAFE_ACTION = /^[a-z][a-z0-9_]{0,63}$/;
const SAFE_CHAIN = /^[a-z0-9][a-z0-9._-]{0,31}$/i;
const HEX_HASH = /^[a-f0-9]{64}$/i;
const SAFE_PATH = /^\/[a-z0-9/_-]*$/i;

@Injectable({ providedIn: 'root' })
export class AnalyticsService {
  private readonly platformId = inject(PLATFORM_ID);
  private readonly doc = inject(DOCUMENT);
  private readonly router = inject(Router);
  private readonly destroyRef = inject(DestroyRef);
  private booted = false;
  private readonly consentListeners = new Set<
    (choice: 'granted' | 'denied' | null) => void
  >();
  private storageBound = false;

  /** Load GA4 on the production host with Consent Mode v2 defaults. */
  init(): void {
    if (!isPlatformBrowser(this.platformId) || !this.isProductionHost()) {
      return;
    }
    if (this.booted) {
      return;
    }
    this.booted = true;
    this.installStub();
    window.gtag?.('consent', 'default', { ...CONSENT_DENIED });
    this.applySavedConsent();
    this.listenForConsentStorage();
    this.ensureScript();
    window.gtag?.('js', new Date());
    window.gtag?.('config', GA_MEASUREMENT_ID, { send_page_view: false });
    this.listenForPageViews();
  }

  needsBanner(): boolean {
    return (
      isPlatformBrowser(this.platformId) &&
      this.isProductionHost() &&
      this.readConsent() === null
    );
  }

  grantAnalytics(): void {
    this.persistConsent('granted');
    this.updateConsent('granted');
    this.notifyConsent('granted');
  }

  denyAnalytics(): void {
    this.persistConsent('denied');
    this.updateConsent('denied');
    this.notifyConsent('denied');
  }

  onConsentChange(
    listener: (choice: 'granted' | 'denied' | null) => void,
  ): () => void {
    this.consentListeners.add(listener);
    return () => this.consentListeners.delete(listener);
  }

  track(event: string, params?: AnalyticsParams): void {
    if (!this.booted || typeof window.gtag !== 'function') {
      return;
    }
    window.gtag('event', event, this.sanitize(params));
  }

  private listenForPageViews(): void {
    const sub = this.router.events
      .pipe(
        filter(
          (event): event is NavigationEnd => event instanceof NavigationEnd,
        ),
      )
      .subscribe((event) => {
        this.sendPageView(event.urlAfterRedirects);
      });
    this.destroyRef.onDestroy(() => sub.unsubscribe());
    if (this.router.navigated) {
      this.sendPageView(this.router.url);
    }
  }

  private sendPageView(path: string): void {
    this.track('page_view', {
      page_path: this.safePath(path),
      page_title: this.doc.title,
    });
  }

  private sanitize(params?: AnalyticsParams): AnalyticsParams {
    const payload: AnalyticsParams = {};
    if (!params) {
      return payload;
    }
    for (const [key, value] of Object.entries(params)) {
      if (!ALLOWED_PARAMS.has(key)) {
        continue;
      }
      const safe = this.safeValue(key, value);
      if (safe !== undefined) {
        payload[key] = safe;
      }
    }
    return payload;
  }

  private safeValue(
    key: string,
    value: string | number | boolean,
  ): string | number | boolean | undefined {
    if (typeof value === 'boolean' || typeof value === 'number') {
      return undefined;
    }
    const text = value.trim();
    if (key === 'action') {
      return SAFE_ACTION.test(text) ? text : undefined;
    }
    if (key === 'kind') {
      return text === 'deploy' || text === 'transaction' ? text : undefined;
    }
    if (key === 'chain_name') {
      if (SAFE_CHAIN.test(text) && !HEX_HASH.test(text)) {
        return text;
      }
      return 'other';
    }
    if (key === 'page_path') {
      return this.safePath(text);
    }
    if (key === 'page_title') {
      return text.slice(0, 80);
    }
    return undefined;
  }

  private safePath(path: string): string {
    const pagePath = path.split('?')[0]?.split('#')[0] || '/';
    if (pagePath === '' || pagePath === '/') {
      return '/';
    }
    return SAFE_PATH.test(pagePath) ? pagePath : '/';
  }

  private applySavedConsent(): void {
    const stored = this.readConsent();
    if (stored) {
      this.updateConsent(stored);
    }
  }

  private listenForConsentStorage(): void {
    const win = this.doc.defaultView;
    if (!win || this.storageBound) {
      return;
    }
    this.storageBound = true;
    win.addEventListener('storage', (event: StorageEvent) => {
      if (event.key !== null && event.key !== CONSENT_STORAGE_KEY) {
        return;
      }
      const stored = this.readConsent();
      if (stored) {
        this.updateConsent(stored);
      } else {
        this.updateConsent('denied');
      }
      this.notifyConsent(stored);
    });
  }

  private notifyConsent(choice: 'granted' | 'denied' | null): void {
    for (const listener of this.consentListeners) {
      listener(choice);
    }
  }

  private updateConsent(analyticsStorage: 'granted' | 'denied'): void {
    if (typeof window.gtag !== 'function') {
      return;
    }
    window.gtag('consent', 'update', { analytics_storage: analyticsStorage });
  }

  private persistConsent(value: 'granted' | 'denied'): void {
    try {
      this.doc.defaultView?.localStorage.setItem(CONSENT_STORAGE_KEY, value);
    } catch {
      /* private mode */
    }
  }

  private readConsent(): 'granted' | 'denied' | null {
    try {
      const raw =
        this.doc.defaultView?.localStorage.getItem(CONSENT_STORAGE_KEY);
      if (raw === 'granted' || raw === 'denied') {
        return raw;
      }
    } catch {
      /* private mode */
    }
    return null;
  }

  private installStub(): void {
    window.dataLayer = window.dataLayer ?? [];
    if (typeof window.gtag === 'function') {
      return;
    }
    window.gtag = function gtag() {
      // eslint-disable-next-line prefer-rest-params
      window.dataLayer.push(arguments);
    };
  }

  private ensureScript(): void {
    if (this.doc.head.querySelector(`script[src="${GTAG_SRC}"]`)) {
      return;
    }
    const script = this.doc.createElement('script');
    script.async = true;
    script.src = GTAG_SRC;
    this.doc.head.appendChild(script);
  }

  private isProductionHost(): boolean {
    const loc = this.doc.defaultView?.location;
    if (!loc || loc.protocol === 'file:') {
      return false;
    }
    return loc.hostname === GA_HOST;
  }
}
