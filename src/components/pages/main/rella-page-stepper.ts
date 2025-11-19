import {
  LitElement,
  css,
  html,
  type CSSResultGroup,
  type PropertyValues,
} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement, state} from 'lit/decorators.js';
import {classMap} from 'lit/directives/class-map.js';

import {wa} from '@rella/css';

// import '@awesome.me/webawesome/dist/components/zoomable-frame/zoomable-frame.js';
import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/split-panel/split-panel.js';
import '@awesome.me/webawesome/dist/components/input/input.js';

import './rella-grid';

@customElement('rella-page-stepper')
export class RellaPageStepper extends LitElement {
  static styles: CSSResultGroup = [
    css`
      ${unsafeCSS(wa)}
    `,
    css`
      :host {
        transition: all 1s allow-discrete;
        --show-dock: 1;
        --dock-content-visibility: if(
          style(--show-dock: 1): visible; else: hidden;
        );
      }
    `,
    css`
      .grid-container {
        display: grid;
        place-items: start;
        height: 100vh;
        weight: 100vw;
      }
      .header-container {
        background-color: magenta;
      }
      .editor-container {
        flex: 1;
      }
      .table-container {
        flex: 1;
      }
      .left-column {
        background: #f0f0f0;
      }
      .right-column {
        grid-row: 1 / 3;
        grid-column: 2 / 3;
        display: flex;
        flex-direction: column;
        overflow: hidden;
      }
      .bottom-column {
        grid-column: 1 / 3;
        background-color: orange;
      }

      :host .rella-panel {
        width: 300px;
        opacity: 0;
        transform: translateX(-100%);
        content-visibility: hidden;
        contain-intrinsic-size: 300px 100%;
        transition:
          opacity 0.5s ease,
          transform 0.5s ease,
          content-visibility 0.5s allow-discrete;
      }
      :host .rella-panel.visible {
        opacity: 1;
        transform: translateX(0);
        content-visibility: visible;
      }
      :host .step {
        display: flex;
        place-items: center;
        gap: 16px;
      }
      :host .input {
        box-sizing: border-box;
        border-color: var(--wa-color-neutral-border-normal);
      }
      :host .steps {
        list-style: none;
        display: grid;
        gap: 48px;
      }
      :host .icon {
        box-sizing: border-box;
        width: 48px;
        /*flex: 1;*/
        display: grid;
        place-items: center;
        aspect-ratio: 1 / 1;
        font-size: 20px;
        border-width: 1px;
        border-style: solid;
        border-color: var(--wa-color-neutral-border-loud);
      }
    `,
  ];

  @state()
  accessor showDock = false;

  onSubmit(e: Event) {
    //e.stopPropagation();
    e.preventDefault();
    console.log(e);
    // alert('All fields are valid!');
    // @ts-ignore
  }

  constructor() {
    super();
    const buttonStateChanged = (e: Event) => {
      e.stopPropagation();
      e.preventDefault();
      console.log(e);
      // @ts-ignore
      this.showDock = e.detail.active;
    };

    // const submitButton = (e: Event) => {
    //   //e.stopPropagation();
    //   e.preventDefault();
    //   console.log(e);
    //   alert('All fields are valid!');
    //   // @ts-ignore
    // };

    this.addEventListener('button-state-changed', buttonStateChanged);
    // this.addEventListener('submit', submitButton);
  }

  protected willUpdate(changedProps: PropertyValues): void {
    if (changedProps.has('showDock')) {
      console.log('showDock changed');
      this.style.setProperty('--show-dock', this.showDock ? '1' : '0');
    }
  }

  render() {
    const dockClasses = {
      'rella-panel': true,
      visible: this.showDock,
    };
    return html`
      <form
        id="db-connect-form"
        name="db-connect-form"
        class="grid-container input-validation-required"
        style="height: fit-content;"
        @submit=${this.onSubmit}
      >
        <fieldset name="hostname">
          <div class="step">
            <div class="wa-border-radius-m icon">
              <wa-icon name="1"></wa-icon>
            </div>
            <wa-input with-clear class="input" placeholder="Имя хоста">
              <wa-icon name="server" slot="end"></wa-icon>
            </wa-input>
          </div>
        </fieldset>
        <fieldset name="port" disabled>
          <div class="step">
            <div class="step">
              <div class="wa-border-radius-m icon">
                <wa-icon name="1"></wa-icon>
              </div>
              <wa-input with-clear class="input">
                <wa-icon name="server" slot="end"></wa-icon>
              </wa-input>
            </div>
          </div>
        </fieldset>
        <fieldset name="username" disabled>
          <div class="step">
            <div class="wa-border-radius-m icon">
              <wa-icon name="1"></wa-icon>
            </div>
            <wa-input with-clear class="input">
              <wa-icon name="server" slot="end"></wa-icon>
            </wa-input>
          </div>
        </fieldset>

        <fieldset name="password" disabled>
          <div class="step">
            <div class="wa-border-radius-m icon">
              <wa-icon name="1"></wa-icon>
            </div>
            <wa-input with-clear class="input">
              <wa-icon name="server" slot="end"></wa-icon>
            </wa-input>
          </div>
        </fieldset>
        <wa-button type="submit" variant="brand">Submit</wa-button>
      </form>
    `;
  }
}
