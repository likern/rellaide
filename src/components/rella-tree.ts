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

      <!--<div>
        <rella-tree-button></rella-tree-button>
        <rella-tree-button></rella-tree-button>
      </div>-->
    `;
  }
}
