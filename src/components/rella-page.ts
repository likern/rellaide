import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {RellaElement} from './rella-element';
import {customElement, property, state} from 'lit/decorators.js';
import {classMap} from 'lit/directives/class-map.js';
//import {RellaPanel} from './rella-panel';

// import * as wastyle from '@awesome.me/webawesome/dist/styles/themes/default.css';
// <!--<link rel="stylesheet" href="/dist/styles/webawesome.css" />-->

@customElement('rella-page')
export class RellaPage extends RellaElement {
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

  render() {
    //const split_words = this.words.split(' ');
    // const finalIdx =
    //   (this.idx > 0 ? this.idx : this.idx + split_words.length) %
    //   split_words.length;
    return html` <rella-panel></rella-panel> `;
  }

  // tickToNextWord = () => {
  //   this.idx += this.playDirection;
  // };

  // switchDirection = () => {
  //   this.playDirection *= -1;
  // };
}
