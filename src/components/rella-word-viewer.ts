import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import {classMap} from 'lit/directives/class-map.js';
import * as revogrid from '@revolist/revogrid';
import {RellaElement} from './rella-element';

@customElement('rella-word-viewer')
export class RellaWordViewer extends RellaElement {
  static styles?: CSSResultGroup = css`
    :host {
      color: violet;
      cursor: pointer;
      padding: 2em;
      display: block;
      text-align: center;
      background-color: white;
    }
    pre {
      font-size: 2em;
      background-color: white;
      padding: 0.2em;
    }
    .backwards {
      background-color: violet;
      color: white;
    }
  `;

  @state()
  private accessor idx: number = 0;
  @state()
  private accessor playDirection: number = 1;

  @property({type: String, reflect: true})
  accessor words: string = 'I ❤️ YOU';

  private intervalTimer?: number;

  override connectedCallback() {
    super.connectedCallback();
    this.intervalTimer = setInterval(this.tickToNextWord, 1000);
  }

  override disconnectedCallback() {
    super.disconnectedCallback();
    clearInterval(this.intervalTimer);
    this.intervalTimer = undefined;
  }

  render() {
    const split_words = this.words.split(' ');
    const finalIdx =
      (this.idx > 0 ? this.idx : this.idx + split_words.length) %
      split_words.length;
    return html`
      <pre
        @click=${this.switchDirection}
        class="${classMap({backwards: this.playDirection === -1})}"
      >
        ${split_words[finalIdx]}
      </pre
      >
      <revogrid>
        <revogrid-column id="id" title="ID" width="100"></revogrid-column>
        <revogrid-column id="name" title="Name" width="200"></revogrid-column>
        <revogrid-column id="age" title="Age" width="100"></revogrid-column>
      </revogrid>
    `;
  }

  tickToNextWord = () => {
    this.idx += this.playDirection;
  };

  switchDirection = () => {
    this.playDirection *= -1;
  };
}
