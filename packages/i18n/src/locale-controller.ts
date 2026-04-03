import type {AppLocale} from './locale';
import {coerceAppLocale, defaultLocale, localeMeta} from './locale';
import {getLitLocale, setLitLocale} from './lit-localize';
import {ensureWebAwesomeLocale} from './wa-locales';

export interface LocaleChangeDetail {
  locale: AppLocale;
}

export class AppLocaleController extends EventTarget {
  private localeValue: AppLocale = defaultLocale;
  private pending = false;
  private inflight: Promise<void> | null = null;

  get locale(): AppLocale {
    return this.localeValue;
  }

  get dir() {
    return localeMeta[this.localeValue].dir;
  }

  get isPending(): boolean {
    return this.pending;
  }

  detectInitialLocale(): AppLocale {
    if (typeof document !== 'undefined') {
      const fromDom = document.documentElement.lang;
      if (fromDom) {
        return coerceAppLocale(fromDom);
      }
    }

    if (typeof navigator !== 'undefined') {
      return coerceAppLocale(navigator.language);
    }

    return defaultLocale;
  }

  async init(locale?: AppLocale): Promise<void> {
    const resolved = locale ?? this.detectInitialLocale();
    await this.applyLocale(resolved);
  }

  async setLocale(locale: AppLocale): Promise<void> {
    if (locale === this.localeValue && !this.pending) {
      return;
    }

    if (this.inflight) {
      return this.inflight;
    }

    this.pending = true;
    this.dispatchStatus();

    this.inflight = this.applyLocale(locale).finally(() => {
      this.pending = false;
      this.inflight = null;
      this.dispatchStatus();
    });

    return this.inflight;
  }

  private async applyLocale(locale: AppLocale): Promise<void> {
    await ensureWebAwesomeLocale(locale);

    if (typeof document !== 'undefined') {
      document.documentElement.lang = locale;
      document.documentElement.dir = localeMeta[locale].dir;
    }

    await setLitLocale(locale);

    this.localeValue = locale;
    this.dispatchChange();
  }

  private dispatchChange(): void {
    this.dispatchEvent(
      new CustomEvent<LocaleChangeDetail>('locale-change', {
        detail: {locale: this.localeValue},
      })
    );
  }

  private dispatchStatus(): void {
    this.dispatchEvent(
      new CustomEvent('locale-status-change', {
        detail: {
          locale: this.localeValue,
          pending: this.pending,
        },
      })
    );
  }
}

export const appLocaleController = new AppLocaleController();

export function getAppLocale(): AppLocale {
  const active = getLitLocale();
  return coerceAppLocale(active);
}

export async function initAppLocale(locale?: AppLocale): Promise<void> {
  await appLocaleController.init(locale);
}

export async function setAppLocale(locale: AppLocale): Promise<void> {
  await appLocaleController.setLocale(locale);
}
