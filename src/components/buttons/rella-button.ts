import {
  LitElement,
  css,
  html,
  type CSSResultGroup,
  type PropertyValues,
} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';

import {wa} from '@rella/css';

import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/tree/tree.js';
import '@awesome.me/webawesome/dist/components/tree-item/tree-item.js';

@customElement('rella-button')
export class RellaButton extends LitElement {
  static styles: CSSResultGroup = [
    css`
      ${unsafeCSS(wa)}
    `,
    css`
      :host {
        --button-color: auto;
        /*--background-color: white;*/
        --border-color: transparent;
      }
    `,
    css`
      wa-button::part(base) {
        background-color: transparent;
        color: var(--button-color);
        padding: 0.4em;
        border-style: dashed;
        border-width: 1px;
        border-color: var(--border-color);
        /*color: green;*/
        font-size: 100%;
        /*clip-path: circle(45% at 50% 50%);*/
        /*border-radius: 1px;*/
        /*padding: 0.5em 1em;*/
        height: auto;
        width: auto;
      }
    `,
  ];

  @property({type: Boolean})
  accessor active = false;

  render() {
    return html`
      <wa-button size="small" appearance="plain" @click="${this.#onClick}">
        <wa-icon name="folder-tree" label="Tree"></wa-icon>
      </wa-button>
    `;
  }

  protected willUpdate(changedProps: PropertyValues): void {
    if (changedProps.has('active')) {
      const newColor = this.active ? 'blue' : 'auto';
      this.style.setProperty('--button-color', newColor);
      // this.style.setProperty(
      //   '--border-color',
      //   this.active ? newColor : 'transparent'
      // );
    }
  }

  async #onClick() {
    this.active = !this.active;
    await this.updateComplete;
    const event = new CustomEvent('button-state-changed', {
      detail: {active: this.active},
      bubbles: true,
      composed: true,
    });
    this.dispatchEvent(event);
  }
}
