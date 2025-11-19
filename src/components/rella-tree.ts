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

@customElement('rella-tree')
export class RellaTree extends LitElement {
  static styles: CSSResultGroup = [
    css`
      ${unsafeCSS(wa)}
    `,
    css`
      :host {
        display: grid;
        grid-template-rows: 1fr;
      }
      :host wa-tree::part(base) .wa-tree {
        /*--flank-size: 100%;*/
        /*background-color: purple;*/

        /*flex: 1;*/
        /*display: flex;*/
      }
    `,
  ];

  render() {
    return html`
      <wa-tree class="tree-with-lines wa-align-items-stretch">
        <wa-tree-item expanded>
          Deciduous
          <wa-tree-item>Birch</wa-tree-item>
          <wa-tree-item expanded>
            Maple
            <wa-tree-item>Field maple</wa-tree-item>
            <wa-tree-item>Red maple</wa-tree-item>
            <wa-tree-item>Sugar maple</wa-tree-item>
          </wa-tree-item>
          <wa-tree-item>Oak</wa-tree-item>
        </wa-tree-item>

        <wa-tree-item>
          Coniferous
          <wa-tree-item>Cedar</wa-tree-item>
          <wa-tree-item>Pine</wa-tree-item>
          <wa-tree-item>Spruce</wa-tree-item>
        </wa-tree-item>

        <wa-tree-item>
          Non-trees
          <wa-tree-item>Bamboo</wa-tree-item>
          <wa-tree-item>Cactus</wa-tree-item>
          <wa-tree-item>Fern</wa-tree-item>
        </wa-tree-item>
      </wa-tree>

      <div class="button-group-toolbar">
        <wa-button-group label="History">
          <wa-button id="undo-button"
            ><wa-icon name="undo" variant="solid" label="Undo"></wa-icon
          ></wa-button>
          <wa-button id="redo-button"
            ><wa-icon name="redo" variant="solid" label="Redo"></wa-icon
          ></wa-button>
        </wa-button-group>

        <wa-button-group label="Formatting">
          <wa-button id="button-bold"
            ><wa-icon name="bold" variant="solid" label="Bold"></wa-icon
          ></wa-button>
          <wa-button id="button-italic"
            ><wa-icon name="italic" variant="solid" label="Italic"></wa-icon
          ></wa-button>
          <wa-button id="button-underline"
            ><wa-icon
              name="underline"
              variant="solid"
              label="Underline"
            ></wa-icon
          ></wa-button>
        </wa-button-group>

        <wa-button-group label="Alignment">
          <wa-button id="button-align-left" size="small">
            <wa-icon
              name="align-left"
              variant="solid"
              label="Align Left"
            ></wa-icon>
          </wa-button>
          <wa-button
            size="small"
            appearance="filled-outlined"
            variant="neutral"
            <!--style="width: 100%;"-->
          >
            <wa-icon
              name="plus"
              variant="regular"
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
        </wa-button-group>
      </div>

      <wa-tooltip for="undo-button">Undo</wa-tooltip>
      <wa-tooltip for="redo-button">Redo</wa-tooltip>
      <wa-tooltip for="button-bold">Bold</wa-tooltip>
      <wa-tooltip for="button-italic">Italic</wa-tooltip>
      <wa-tooltip for="button-underline">Underline</wa-tooltip>

      <wa-tooltip for="button-align-left">Align Left</wa-tooltip>
      <wa-tooltip for="button-align-center">Align Center</wa-tooltip>
      <wa-tooltip for="button-align-right">Align Right</wa-tooltip>

      <!--<style>
        .button-group-toolbar wa-button-group:not(:last-of-type) {
          margin-right: var(--wa-space-xs);
        }
      </style>-->

      <!--<div>
        <rella-tree-button></rella-tree-button>
        <rella-tree-button></rella-tree-button>
      </div>-->
    `;
  }
}
