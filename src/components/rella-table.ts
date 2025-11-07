import {LitElement, css, html, type CSSResultGroup} from 'lit';
import {unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import {classMap} from 'lit/directives/class-map.js';
import type {ColumnRegular} from '@revolist/revogrid';
import {RellaElement} from './rella-element';

// Убедитесь, что defineCustomElements() вызвана где-то в вашем приложении

@customElement('rella-table')
export class RellaTable extends LitElement {
  private columns: ColumnRegular[] = [
    {prop: 'name', name: 'Имя', size: 200},
    {prop: 'age', name: 'Возраст', size: 100},
    {prop: 'city', name: 'Город', size: 150},
  ];

  private rows: any[] = [
    {name: 'Иван', age: 25, city: 'Москва'},
    {name: 'Мария', age: 30, city: 'Санкт-Петербург'},
    {name: 'Петр', age: 22, city: 'Новосибирск'},
  ];

  static styles?: CSSResultGroup = [
    css`
      :host revo-grid {
        box-sizing: border-box;
      }
    `,
  ];

  render() {
    return html`
      <revo-grid
        .columns="${this.columns}"
        .source="${this.rows}"
        rowHeaders
        hide-attribution
      ></revo-grid>
    `;
  }
}

// @customElement('v-table')
// class Table extends LitElement {
//   static styles?: CSSResultGroup = css`
//     :host {
//       color: violet;
//       cursor: pointer;
//       padding: 2em;
//       display: block;
//       text-align: center;
//       background-color: white;
//     }
//     pre {
//       font-size: 2em;
//       background-color: white;
//       padding: 0.2em;
//     }
//     .backwards {
//       background-color: violet;
//       color: white;
//     }
//   `;

//   @state()
//   private accessor idx: number = 0;
//   @state()
//   private accessor playDirection: number = 1;

//   @property({type: String, reflect: true})
//   accessor words: string = 'I ❤️ YOU';

//   private intervalTimer?: number;

//   // Enable editing for specific columns
//   private columns = [
//     {prop: 'id', name: 'ID', readonly: true},
//     {prop: 'name', name: 'Name'},
//     {prop: 'price', name: 'Price', editable: true},
//   ];

//   // Set data source
//   private source = [
//     {id: 1, name: 'Apple', price: 1.2},
//     {id: 2, name: 'Banana', price: 0.5},
//   ];

//   // override connectedCallback() {
//   //   super.connectedCallback();
//   //   this.intervalTimer = setInterval(this.tickToNextWord, 1000);
//   // }

//   // override disconnectedCallback() {
//   //   super.disconnectedCallback();
//   //   clearInterval(this.intervalTimer);
//   //   this.intervalTimer = undefined;
//   // }

//   render() {
//     const split_words = this.words.split(' ');
//     const finalIdx =
//       (this.idx > 0 ? this.idx : this.idx + split_words.length) %
//       split_words.length;
//     return html`
//       <revo-grid
//         theme="compact"
//         columns=${this.columns}
//         source=${this.source}
//       />
//     `;
//   }

// tickToNextWord = () => {
//   this.idx += this.playDirection;
// };

// switchDirection = () => {
//   this.playDirection *= -1;
// };
//}
