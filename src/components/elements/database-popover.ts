import {LitElement, html, css} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import type {PropertyValues, TemplateResult} from 'lit'; // TypeScript strictness in v3

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/popover/popover.js';
import '@awesome.me/webawesome/dist/components/input/input.js';
import '@awesome.me/webawesome/dist/components/textarea/textarea.js';
import '@awesome.me/webawesome/dist/components/switch/switch.js';
import '@awesome.me/webawesome/dist/components/callout/callout.js';

import {borderBoxReset} from '@rella/css';

import {createTauRPCProxy} from '@rella/api';
import type {ConnectionData} from '@rella/api';

const api = createTauRPCProxy();

@customElement('database-popover')
export class DatabasePopover extends LitElement {
  static styles = [
    borderBoxReset,
    css`
      :host {
        --form-gap: 1rem;
        --field-gap: 0.5rem;
        --border-radius: 0.5rem;
        --input-bg: #f8f9fa;
        --input-border: 1px solid #dee2e6;
        --focus-color: #0d6efd;
      }
      .connection-form {
        display: grid;
        grid-template-columns: 1fr;
        gap: var(--form-gap);
        max-width: min-content;
        padding: 1rem;
      }

      .host-port-row {
        display: grid;
        grid-template-columns: 3fr 1fr;
        gap: var(--field-gap);
        grid-column: 1; /* Занимает всю ширину родителя */
      }

      .form-field {
        display: contents; /* "Распределяет" содержимое в Grid-родителя для минимального DOM-воздействия */
      }

      .form-field label {
        display: block;
        margin-bottom: 0.25rem;
        font-size: 0.875rem;
        font-weight: 500;
        color: #6c757d;
      }

      .form-field input {
        display: block;
        width: 100%; /* Заполняет Grid-клетку */
        padding: 0.5rem;
        border: var(--input-border);
        border-radius: var(--border-radius);
        background: var(--input-bg);
        font-size: 1rem;
        transition:
          border-color 0.15s ease,
          box-shadow 0.15s ease; /* Минимальная анимация, без GPU-ускорения */
      }

      .form-field input:focus-visible {
        outline: none;
        border-color: var(--focus-color);
        box-shadow: 0 0 0 0.2rem rgba(13, 110, 253, 0.25);
      }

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

      .connect-btn:hover {
        background: #0b5ed7;
      }

      .connect-btn:active {
        transform: translateY(1px); /* Легкий feedback без JS */
      }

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
      wa-input,
      wa-textarea {
        /*width: 100%;*/
      }
      wa-button {
        /*align-self: flex-end;*/
      }
      fieldset {
        all: unset;
        /*border: none;*/
      }
    `,
  ];

  /**
   * Reactive property for popover open state.
   * Reflects to 'open' attribute (presence-based: open="" when true).
   */
  @state()
  private accessor open = false;

  /**
   * Internal state for hostname (reactive, but not reflected).
   */
  @state()
  accessor #hostname = '';

  @state()
  accessor #port = '';

  @state()
  accessor #dbname = '';

  @state()
  accessor #user = '';

  @state()
  accessor #password = '';

  // protected willUpdate(changedProps: PropertyValues): void {
  //   if (changedProps.has('open')) {
  //     console.log('open changed');
  //     // this.style.setProperty('--show-dock', this.showDock ? '1' : '0');
  //   }
  // }

  /**
   * Toggle open state (called from @click).
   */
  private toggleOpen(e: MouseEvent): void {
    // e.preventDefault();
    e.stopPropagation(); // Блокируем auto-toggle от wa-popover listener на anchor
    console.log(this.open);
    this.open = !this.open;
    console.log(this.open);
    // if (this.open) {
    //   // Post-toggle: focus input (в updateComplete для post-render)
    //   this.updateComplete.then(() => {
    //     const input = this.renderRoot.querySelector<HTMLElement>('#host-input');
    //     input?.focus();
    //   });
    // }
  }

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

  async #handleSubmit(e: SubmitEvent) {
    e.preventDefault();

    const formData = new FormData(e.target as HTMLFormElement);

    console.table([...formData.entries()]);

    let conn: ConnectionData = {
      host: formData.get('host') as string,
      port: formData.get('port') as string,
      user: formData.get('user') as string,
      password: formData.get('password') as string,
      dbname: formData.get('dbname') as string,
      options: formData.get('options') as string,
    };

    let res = await api.connect(conn);
    // console.log(`[#handleSubmit] ${res}`);
  }

  // Lifecycle: Setup global listeners when connected.
  connectedCallback(): void {
    super.connectedCallback();
    // Document listeners: cheap delegation, no perf hit (one per component instance).
    // document.addEventListener('keydown', this.handleKeydown);
    // document.addEventListener('click', this.#handleDocumentClick);
  }

  // Lifecycle: Cleanup to avoid leaks (critical in Tauri dynamic UIs).
  disconnectedCallback(): void {
    // document.removeEventListener('keydown', this.handleKeydown);
    // document.removeEventListener('click', this.#handleDocumentClick);
    super.disconnectedCallback();
  }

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
    return html`
      <form
        id="database-form"
        class="connection-form"
        @submit=${this.#handleSubmit}
      >
        <fieldset class="host-port-row">
          <wa-input
            id="host-input"
            name="host"
            placeholder="Имя хоста"
            defaultValue="localhost"
            size="small"
            .value=${this.#hostname}
            @input=${(e: Event) => {
              this.#hostname = (e.target as HTMLInputElement).value;
            }}
          >
            <wa-icon name="server" slot="start"></wa-icon>
          </wa-input>
          <wa-input
            id="port-input"
            name="port"
            type="number"
            inputmode="decimal"
            without-spin-buttons
            placeholder="Номер порта"
            defaultValue="5432"
            size="small"
            .value=${this.#port}
            @input=${(e: Event) => {
              this.#port = (e.target as HTMLInputElement).value;
            }}
          >
            <wa-icon name="ethernet" slot="start"></wa-icon>
          </wa-input>
        </fieldset>

        <wa-input
          id="data-base-name-input"
          name="dbname"
          placeholder="Название базы"
          size="small"
          .value=${this.#dbname}
          @input=${(e: Event) => {
            this.#dbname = (e.target as HTMLInputElement).value;
          }}
        >
          <wa-icon name="database" slot="start"></wa-icon>
        </wa-input>

        <wa-input
          id="user-input"
          name="user"
          placeholder="Имя пользователя"
          size="small"
          .value=${this.#user}
          @input=${(e: Event) => {
            this.#user = (e.target as HTMLInputElement).value;
          }}
        >
          <wa-icon name="user" slot="start"></wa-icon>
        </wa-input>

        <wa-input
          id="password-input"
          name="password"
          type="password"
          placeholder="Пароль"
          password-toggle
          size="small"
          .value=${this.#password}
          @input=${(e: Event) => {
            this.#password = (e.target as HTMLInputElement).value;
          }}
        >
          <wa-icon name="key" slot="start"></wa-icon>
        </wa-input>

        <!-- Optional textarea for details (e.g., PG credentials). -->
        <!--<wa-textarea placeholder="Options" size="small" rows="3"> </wa-textarea>-->

        <!-- Connect button: explicit close after action. -->
        <wa-button
          variant="neutral"
          appearance="filled"
          type="submit"
          size="small"
          class="connect-btn"
        >
          <!--<wa-icon slot="start" name="plus"></wa-icon>-->
          <wa-icon slot="end" name="play"></wa-icon>
          Подключиться
        </wa-button>

        <wa-switch></wa-switch>
        <div
          style="align-items: center; box-sizing: border-box; background-color: #f9f9f9;"
        >
          <wa-switch></wa-switch>
          <div
            style="display: flex; align-items: center; box-sizing: border-box;"
          >
            <p style="flex: 1;">Автоматически подключаться при запуске</p>
            <wa-icon
              slot="icon"
              name="link"
              variant="regular"
              style="font-size: 1.3em;"
            ></wa-icon>
          </div>

          <!--<wa-callout variant="brand" appearance="filled-outlined">
            <wa-icon slot="icon" name="fill-drip" variant="regular"></wa-icon>
            Автоматически подключатсья к этой базе данных в следующий раз
          </wa-callout>-->
        </div>
        <div
          style="display: flex; align-items: center; box-sizing: border-box;"
        >
          <wa-switch style="flex: 1;"
            >Автоматически подключаться при запуске</wa-switch
          >
          <wa-icon
            slot="icon"
            name="link"
            variant="regular"
            style="font-size: 1.3em;"
          ></wa-icon>
        </div>
        <div>
          <wa-callout variant="brand" appearance="filled-outlined">
            <wa-icon slot="icon" name="fill-drip" variant="regular"></wa-icon>
            Автоматически подключатсья к этой базе данных в следующий раз
          </wa-callout>
        </div>
      </form>
    `;
  }
}
