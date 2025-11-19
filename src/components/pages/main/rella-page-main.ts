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

import '@awesome.me/webawesome/dist/components/button/button.js';
import '@awesome.me/webawesome/dist/components/split-panel/split-panel.js';

import './rella-grid';

@customElement('rella-page-main')
export class RellaPageMain extends LitElement {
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
        grid-template-columns: 300px 1fr;
        grid-template-rows: fit-content(100%) 1fr fit-content(100%);
        height: 100vh;
        weight: 100vw;
        overflow: hidden;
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
      .icon {
      }
      :host .timeline {
        display: grid;
        place-items: center;
        padding: 4px;
        width: fit-content;
        aspect-ratio: 1 / 1;
        font-size: 28px;
        box-sizing: border-box;
        border-radius: 12px;
        border-width: 3px;
        border-style: solid;
        border-color: var(--wa-color-neutral-border-normal);

        /*padding: 5px;*/
        /*border-radius: 5px;*/
        /*--flank-size: 100%;*/
        /*background-color: purple;*/

        /*flex: 1;*/
        /*display: flex;*/
      }
    `,
  ];

  @state()
  accessor showDock = false;

  constructor() {
    super();
    this.addEventListener('button-state-changed', (e) => {
      e.stopPropagation();
      e.preventDefault();
      console.log(e);
      // @ts-ignore
      this.showDock = e.detail.active;
    });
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
      <div class="grid-container">
        <div class="header-container">
          <!--<wa-button
            size="small"
            appearance="filled-outlined"
            variant="neutral"
            style="width: 100%;"
            >Connect</wa-button
          >-->
        </div>
        <div class="left-column">
          <!--<rella-tree></rella-tree>-->
        </div>
        <div class="right-column">
          <div class="timeline">
            <wa-icon name="1"></wa-icon>
            <wa-input></wa-input>
          </div>
          <!--<rella-table class="table-container"></rella-table>-->
          <!--<rella-editor class="editor-container"></rella-editor>-->
        </div>
        <!--<div class="bottom-column">
          <rella-button></rella-button>
        </div>-->
      </div>
      <main class="grid"></main>
    `;
  }
}
