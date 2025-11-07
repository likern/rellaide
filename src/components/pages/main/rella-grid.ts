import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement} from 'lit/decorators.js';

import {wa} from '@rella/css';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/split-panel/split-panel.js';

@customElement('rella-page-main-grid')
export class RellaPageMainGrid extends LitElement {
  static styles: CSSResultGroup = [
    css`
      ${unsafeCSS(wa)}
    `,
    css`
      .placeholder {
        min-block-size: 300px;
        background-color: var(--wa-color-neutral-fill-quiet);
        border: dashed var(--wa-border-width-s)
          var(--wa-color-neutral-border-normal);
        border-radius: var(--wa-border-radius-l);
      }
      .wa-flank {
        padding: 10pt;
      }
      :host {
        display: flex;
        flex-direction: row;
        align-items: stretch;
        height: 100%;
        flex: 1;
      }
    `,
  ];

  render() {
    return html`
      <main>
        <div class="wa-flank">
          <rella-tree></rella-tree>
          <div class="wa-stack"></div>
        </div>
      </main>
    `;
  }
}
