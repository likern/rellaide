import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import type {PropertyValues, TemplateResult} from 'lit'; // TypeScript strictness in v3

// import '@awesome.me/webawesome/dist/components/button/button.js';
// import '@awesome.me/webawesome/dist/components/icon/icon.js';
// import '@awesome.me/webawesome/dist/components/popover/popover.js';
// import '@awesome.me/webawesome/dist/components/input/input.js';
// import '@awesome.me/webawesome/dist/components/textarea/textarea.js';

import '@awesome.me/webawesome-pro/dist/components/page/page.js';
import '@awesome.me/webawesome-pro/dist/components/button/button.js';
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';
// import '@awesome.me/webawesome/dist/components/avatar/avatar.js';
// import '@awesome.me/webawesome/dist/components/icon/icon.js';
// import badger from '../assets/badger.png';
import me from '../assets/me.jpg';

// import {createTauRPCProxy} from '@rella/api';
import type {ConnectionData} from '@rella/api';

// const api = createTauRPCProxy();

@customElement('site-main-page')
export class SiteMainPage extends LitElement {
  static styles = css`
    ${unsafeCSS(utils)} /*:host {
      --form-gap: 1rem;
      --field-gap: 0.5rem;
      --border-radius: 0.5rem;
      --input-bg: #f8f9fa;
      --input-border: 1px solid #dee2e6;
      --focus-color: #0d6efd;
    }*/
    /*.connection-form {
      display: grid;
      grid-template-columns: 1fr;
      gap: var(--form-gap);
      max-width: min-content;
      padding: 1rem;
    }*/

    /*.host-port-row {
      display: grid;
      grid-template-columns: 3fr 1fr;
      gap: var(--field-gap);
      grid-column: 1;
    }

    .form-field {
      display: contents;
    }

    .form-field label {
      display: block;
      margin-bottom: 0.25rem;
      font-size: 0.875rem;
      font-weight: 500;
      color: #6c757d;
    }*/

    /*.form-field input {
      display: block;
      width: 100%;
      padding: 0.5rem;
      border: var(--input-border);
      border-radius: var(--border-radius);
      background: var(--input-bg);
      font-size: 1rem;
      transition:
        border-color 0.15s ease,
        box-shadow 0.15s ease;
    }*/

    .team {
      display: grid;
      grid-template-columns: 1fr 1fr 1fr;
      grid-template-rows: 256px;
      gap: 2rem;
      /*align-items: stretch;*/
    }

    /*.form-field input:focus-visible {
      outline: none;
      border-color: var(--focus-color);
      box-shadow: 0 0 0 0.2rem rgba(13, 110, 253, 0.25);
    }*/

    /*.connect-btn {
      grid-column: 1;
      padding: 0.75rem 1rem;
      background: var(--focus-color);
      color: white;
      border: none;
      border-radius: var(--border-radius);
      font-size: 1rem;
      font-weight: 600;
      cursor: pointer;
      transition: background-color 0.15s ease;
    }*/

    /*.connect-btn:hover {
      background: #0b5ed7;
    }

    .connect-btn:active {
      transform: translateY(1px);
    }*/

    /* Адаптивность: на мобильных — все вертикально */
    /*@media (max-width: 480px) {
      .host-port-row {
        grid-template-columns: 1fr;
      }
    }*/
    /*.main {
      min-width: 20rem;
      max-width: 40rem;
      display: grid;
      grid-template-columns: 1fr;
      gap: 1rem;
      padding: 1rem;
      background: white;
      border: 1px solid #ccc;
      border-radius: 4px;
      box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
    }
    .host-port-row {
      display: grid;
      grid-template-columns: 3fr 1fr;
      gap: 1rem;
      grid-column: 1;
    }*/
    /*.popover-content:last-child {
      justify-self: start;
      align-self: start;
      width: min-content;
      height: min-content;
    }*/
  `;

  /**
   * Reactive property for popover open state.
   * Reflects to 'open' attribute (presence-based: open="" when true).
   */
  // @state()
  // private accessor open = false;

  // /**
  //  * Internal state for hostname (reactive, but not reflected).
  //  */
  // @state()
  // accessor #hostname = '';

  // @state()
  // accessor #port = '';

  // @state()
  // accessor #dbname = '';

  // @state()
  // accessor #user = '';

  // @state()
  // accessor #password = '';

  // protected willUpdate(changedProps: PropertyValues): void {
  //   if (changedProps.has('open')) {
  //     console.log('open changed');
  //     // this.style.setProperty('--show-dock', this.showDock ? '1' : '0');
  //   }
  // }

  /**
   * Toggle open state (called from @click).
   */
  // private toggleOpen(e: MouseEvent): void {
  //   // e.preventDefault();
  //   e.stopPropagation(); // Блокируем auto-toggle от wa-popover listener на anchor
  //   console.log(this.open);
  //   this.open = !this.open;
  //   console.log(this.open);
  //   // if (this.open) {
  //   //   // Post-toggle: focus input (в updateComplete для post-render)
  //   //   this.updateComplete.then(() => {
  //   //     const input = this.renderRoot.querySelector<HTMLElement>('#host-input');
  //   //     input?.focus();
  //   //   });
  //   // }
  // }

  /**
   * Close on Escape (document delegation).
   */
  // private handleKeydown(e: KeyboardEvent): void {
  //   if (e.key === 'Escape' && this.open) {
  //     e.preventDefault(); // Prevent default browser behavior.
  //     this.open = false;
  //   }
  // }

  /**
   * Close on outside click (document delegation: single listener).
   */
  // #handleDocumentClick(e: MouseEvent): void {
  //   console.log(
  //     `[#handleDocumentClick] open=${this.open}, target=${e.target}, contains=${this.contains(e.target as Node)}`
  //   );
  //   if (this.open && !this.contains(e.target as Node)) {
  //     this.open = true;
  //   }
  // }

  // async #handleSubmit(e: SubmitEvent) {
  //   e.preventDefault();

  //   let conn: ConnectionData = {
  //     host: null,
  //     port: null,
  //     user: null,
  //     password: null,
  //     dbname: null,
  //     options: null,
  //   };

  //   // let res = await api.connect(conn);
  //   // console.log(`[#handleSubmit] ${res}`);
  // }

  // Lifecycle: Setup global listeners when connected.
  // connectedCallback(): void {
  //   super.connectedCallback();
  //   // Document listeners: cheap delegation, no perf hit (one per component instance).
  //   // document.addEventListener('keydown', this.handleKeydown);
  //   // document.addEventListener('click', this.#handleDocumentClick);
  // }

  // Lifecycle: Cleanup to avoid leaks (critical in Tauri dynamic UIs).
  // disconnectedCallback(): void {
  //   // document.removeEventListener('keydown', this.handleKeydown);
  //   // document.removeEventListener('click', this.#handleDocumentClick);
  //   super.disconnectedCallback();
  // }

  // Lifecycle: Side-effects after update (e.g., if open changed).
  // protected updated(
  //   changedProperties: Map<string | number | symbol, unknown>
  // ): void {
  //   super.updated(changedProperties);
  //   if (changedProperties.has('open') && !this.open) {
  //     // Post-close: clear input or invoke Tauri (async PG connect).
  //     this.hostname = '';
  //     // Example: invoke Tauri Rust handler (non-blocking via Tokio).
  //     // import { invoke } from '@tauri-apps/api/core';
  //     // if (this.hostname) await invoke('connect_postgres', { hostname: this.hostname });
  //   }
  // }

  render(): TemplateResult {
    // console.log(badger);
    return html`
      <div class="wa-stack">
        <div class="wa-stack">
          <h2>Команда</h2>
          <p>
            Our leadership team is a group of forward-thinking creatives,
            strategists, and problem-solvers united by a passion for great
            design and meaningful digital experiences. With diverse backgrounds
            in web design, development, branding, and user experience, they
            guide our agency with clarity, empathy, and a relentless commitment
            to quality.
          </p>
        </div>
        <div class="team">
          <!--<article class="wa-stack">
            <div class="wa-frame">
              <img src="${me}" />
            </div>
            <div class="wa-stack wa-gap-xs">
              <span class="wa-heading-m">Виктор Малов</span>
              <span class="wa-caption-s"
                >Основатель / Ведущий исследователь</span
              >
            </div>
          </article>-->

          <!--<div class="wa-placeholder"></div>-->
          <div>
            <img src="${me}" />
          </div>
          <div class="wa-placeholder"></div>
          <div class="wa-placeholder"></div>
        </div>
      </div>
    `;
  }
}
