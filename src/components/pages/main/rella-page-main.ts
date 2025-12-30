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
import '@awesome.me/webawesome/dist/components/popover/popover.js';
import '@awesome.me/webawesome/dist/components/textarea/textarea.js';
import '@awesome.me/webawesome/dist/components/input/input.js';
import '@awesome.me/webawesome/dist/components/dialog/dialog.js';
import '@awesome.me/webawesome/dist/components/switch/switch.js';

import './rella-grid';
import '@rella/ui';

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
        /*background-color: magenta;*/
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
      :host wa-icon {
        font-size: 24px;
        /*--primary-color: green;
        --secondary-color: gold;
        --secondary-opacity: 1;*/
      }
      :host .button-group-toolbar {
        /*background-color: orange;*/
        padding: 4px;
      }
    `,
  ];

  @state()
  accessor showDock = false;

  @state()
  accessor showConnectionPanel = false;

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
      <wa-dialog open label="Настройки соединения" class="dialog-deny-close" style="--width: max-content;">
        <wa-button slot="footer" variant="brand" data-dialog="close">Only this button will close it</wa-button>
         <!--<database-popover></database-popover>-->
         <enhanced-switch></enhanced-switch>
      </wa-dialog>
      <div class="grid-container">
        <div class="header-container">
          <wa-popover>
            <div style="display: flex; flex-direction: column; gap: 1rem;">
              <wa-input placeholder="Small" size="small">
                <wa-icon name="house" slot="start"></wa-icon>
                <wa-icon name="comment" slot="end"></wa-icon>
              </wa-input>
              <!--<wa-textarea placeholder="What's on your mind?" size="small" resize="none" rows="3"></wa-textarea>-->
              <!--<wa-button variant="primary" size="small" data-popover="close"> Submit </wa-button>-->
            </div>
          </wa-popover>

          <!--<wa-button id="popover__autofocus">
            <wa-icon name="comment" slot="start"></wa-icon>
            Feedback
          </wa-button>-->

          <!--<wa-button
            size="small"
            appearance="filled-outlined"
            variant="neutral"
            style="width: 100%;"
            >Connect</wa-button
          >-->
          <div class="button-group-toolbar">
            <!--<wa-button-group label="History">
              <wa-button id="undo-button"
                ><wa-icon name="undo" variant="solid" label="Undo"></wa-icon
              ></wa-button>
              <wa-button id="redo-button"
                ><wa-icon name="redo" variant="solid" label="Redo"></wa-icon
              ></wa-button>
            </wa-button-group>-->

            <wa-button-group label="Formatting" style="display: flex; justify-content: flex-end;">
              <wa-button id="button-new-connection" appearance="plain">
                <!--<wa-icon name="bold" variant="neutral" label="Bold"></wa-icon>-->
                <wa-icon
                  name="database"
                  family="duotone"
                  variant="solid"
                  <!--style="font-size: 24px; --primary-color: green; --secondary-color: gold; --secondary-opacity: 1.0;"-->
                ></wa-icon>
              </wa-button>
              <!--<database-popover></database-popover>-->
              <!--<wa-button id="button-italic"
                ><wa-icon
                  name="italic"
                  variant="neutral"
                  label="Italic"
                ></wa-icon
              ></wa-button>-->
              <!--<wa-button id="button-underline"
                ><wa-icon
                  name="underline"
                  variant="neutral"
                  label="Underline"
                ></wa-icon
              ></wa-button>-->
            </wa-button-group>

            <!--<wa-button-group label="Alignment">
              <wa-button id="button-align-left">
                <wa-icon
                  name="align-left"
                  variant="solid"
                  label="Align Left"
                ></wa-icon>
              </wa-button>
              <wa-button id="button-align-center">
                <wa-icon
                  name="align-center"
                  variant="solid"
                  label="Align Center"
                ></wa-icon>
              </wa-button>
              <wa-button id="button-align-right">
                <wa-icon
                  name="align-right"
                  variant="solid"
                  label="Align Right"
                ></wa-icon>
              </wa-button>
            </wa-button-group>-->
          </div>

          <!--<wa-tooltip for="undo-button">Undo</wa-tooltip>
          <wa-tooltip for="redo-button">Redo</wa-tooltip>
          <wa-tooltip for="button-bold">Bold</wa-tooltip>
          <wa-tooltip for="button-italic">Italic</wa-tooltip>
          <wa-tooltip for="button-underline">Underline</wa-tooltip>

          <wa-tooltip for="button-align-left">Align Left</wa-tooltip>
          <wa-tooltip for="button-align-center">Align Center</wa-tooltip>
          <wa-tooltip for="button-align-right">Align Right</wa-tooltip>-->

          <!--<style>
            .button-group-toolbar wa-button-group:not(:last-of-type) {
              margin-right: var(--wa-space-xs);
            }
          </style>-->
        </div>
        <div class="left-column">
          <!--<rella-tree></rella-tree>-->
        </div>
        <div class="right-column">
          <rella-table class="table-container"></rella-table>
          <rella-editor class="editor-container"></rella-editor>
        </div>
        <!--<div class="bottom-column">
          <rella-button></rella-button>
        </div>-->
      </div>
      <main class="grid"></main>
    `;
  }
}
