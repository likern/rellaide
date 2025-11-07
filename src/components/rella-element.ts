import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement} from 'lit/decorators.js';

// import * as native from '@awesome.me/webawesome/dist/styles/native.css';
// import * as webaw from '@awesome.me/webawesome/dist/styles/webawesome.css';
// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

@customElement('rella-element')
export class RellaElement extends LitElement {
  static styles?: CSSResultGroup = [
    css`
      ${unsafeCSS(utils)}
    `,
  ];

  render() {
    return html``;
  }
}
