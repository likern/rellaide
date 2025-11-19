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

import {tabler} from '@rella/css';

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/split-panel/split-panel.js';

import './rella-grid';

@customElement('rella-page-test')
export class RellaPageTest extends LitElement {
  static styles: CSSResultGroup = [
    css`
      ${unsafeCSS(tabler)}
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
    css``,
  ];

  // @state()
  // accessor showDock = false;

  // constructor() {
  //   super();
  //   this.addEventListener('button-state-changed', (e) => {
  //     e.stopPropagation();
  //     e.preventDefault();
  //     console.log(e);
  //     // @ts-ignore
  //     this.showDock = e.detail.active;
  //   });
  // }

  // protected willUpdate(changedProps: PropertyValues): void {
  //   if (changedProps.has('showDock')) {
  //     console.log('showDock changed');
  //     this.style.setProperty('--show-dock', this.showDock ? '1' : '0');
  //   }
  // }

  render() {
    // const dockClasses = {
    //   'rella-panel': true,
    //   visible: this.showDock,
    // };
    return html`
      <nav class="nav nav-segmented" role="tablist">
        <button
          class="nav-link active"
          role="tab"
          data-bs-toggle="tab"
          aria-selected="true"
          aria-current="page"
        >
          First
        </button>
        <button
          class="nav-link"
          role="tab"
          data-bs-toggle="tab"
          aria-selected="false"
          tabindex="-1"
        >
          Second
        </button>
        <button
          class="nav-link"
          disabled
          role="tab"
          data-bs-toggle="tab"
          aria-selected="false"
          tabindex="-1"
        >
          Disabled
        </button>
      </nav>
    `;
  }
}
