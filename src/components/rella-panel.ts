import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {RellaElement} from './rella-element';
import {customElement, property, state} from 'lit/decorators.js';
import {classMap} from 'lit/directives/class-map.js';
import '@awesome.me/webawesome/dist/components/split-panel/split-panel.js';
import * as wastyle from '@awesome.me/webawesome/dist/styles/themes/default.css';
// <!--<link rel="stylesheet" href="/dist/styles/webawesome.css" />-->

@customElement('rella-panel')
export class RellaPanel extends RellaElement {
  // static styles?: CSSResultGroup = css`
  //   ${unsafeCSS(wastyle)}
  // `;

  // @state()
  // private accessor idx: number = 0;
  // @state()
  // private accessor playDirection: number = 1;

  // @property({type: String, reflect: true})
  // accessor words: string = 'I ❤️ YOU';

  // private intervalTimer?: number;

  // override connectedCallback() {
  //   super.connectedCallback();
  //   this.intervalTimer = setInterval(this.tickToNextWord, 1000);
  // }

  // override disconnectedCallback() {
  //   super.disconnectedCallback();
  //   clearInterval(this.intervalTimer);
  //   this.intervalTimer = undefined;
  // }
  //
  createRenderRoot() {
    return this;
  }

  render() {
    //const split_words = this.words.split(' ');
    // const finalIdx =
    //   (this.idx > 0 ? this.idx : this.idx + split_words.length) %
    //   split_words.length;
    return html`
      <!--<style>
        <link rel="stylesheet" href="/dist/static/css/9515.aaea478d.css" />
      </style>-->
      <wa-split-panel>
        <div
          slot="start"
          style="background: var(--wa-color-surface-lowered); flex: 1; overflow: auto"
        >
          <rella-editor />
        </div>
        <div slot="end">
          <wa-split-panel orientation="vertical" style="height: 400px;">
            <div
              slot="start"
              style="height: 100%; background: var(--wa-color-surface-lowered); display: flex; align-items: center; justify-content: center; overflow: hidden"
            >
              Top
            </div>
            <div
              slot="end"
              style="height: 100%; background: var(--wa-color-surface-lowered); display: flex; align-items: top; justify-content: center; overflow: hidden"
            >
              <rella-table></rella-table>
            </div>
          </wa-split-panel>
        </div>
      </wa-split-panel>
    `;
  }

  // tickToNextWord = () => {
  //   this.idx += this.playDirection;
  // };

  // switchDirection = () => {
  //   this.playDirection *= -1;
  // };
}
