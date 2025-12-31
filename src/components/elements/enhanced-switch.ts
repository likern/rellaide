import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, state} from 'lit/decorators.js';
import type {PropertyValues, TemplateResult} from 'lit';

import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/switch/switch.js';
import '@awesome.me/webawesome/dist/components/tooltip/tooltip.js';

// @ts-ignore
import nativeCSS from '@awesome.me/webawesome/dist/styles/native.css?inline';

@customElement('enhanced-switch')
class EnhancedSwitch extends LitElement {
  static styles = [
    css`
      ${unsafeCSS(nativeCSS)},
    `,
    css`
      tr[selected] {
        /*background-color: var(--wa-color-primary, #ffb700);*/
        background-color: var(--wa-color-brand-fill-normal);
      }

      wa-button[aria-pressed='true'] > wa-icon[family='duotone'] {
        /*--primary-color: var(--on-primary);
        --secondary-color: var(--on-secondary);
        --secondary-opacity: 0.35;*/
        --primary-color: var(--wa-color-brand-on-quiet);
      }
    `,
  ];

  @state()
  accessor connection_id: string | null = null;

  @state()
  accessor conn_at_launch_id: string | null = null;

  private connections = [
    {id: '1', name: '192.168.1.1', target: 'example.com', status: 'Активно'},
    {id: '2', name: '192.168.1.2', target: 'demo.net', status: 'Активно'},
    {id: '3', name: '192.168.1.3', target: 'sample.org', status: 'Неактивно'},
    {id: '4', name: '192.168.2.1', target: 'test.io', status: 'Активно'},
    {
      id: '5',
      name: '192.168.2.2',
      target: 'api.example.com',
      status: 'Активно',
    },
    {id: '6', name: '192.168.2.3', target: 'secure.site', status: 'Ошибка'},
    {id: '7', name: '192.168.3.1', target: 'web.dev', status: 'Активно'},
    {id: '8', name: '192.168.3.2', target: 'portal.com', status: 'Активно'},
    {id: '9', name: '192.168.3.3', target: 'data.net', status: 'Активно'},
    {id: '10', name: '192.168.4.1', target: 'cloud.org', status: 'Неактивно'},
    {id: '11', name: '192.168.4.2', target: 'app.io', status: 'Активно'},
    {id: '12', name: '192.168.4.3', target: 'service.com', status: 'Активно'},
    {id: '13', name: '192.168.5.1', target: 'network.dev', status: 'Активно'},
    {id: '14', name: '192.168.5.2', target: 'host.net', status: 'Ошибка'},
    {id: '15', name: '192.168.5.3', target: 'domain.org', status: 'Активно'},
    {id: '16', name: '192.168.6.1', target: 'link.io', status: 'Активно'},
    {id: '17', name: '192.168.6.2', target: 'site.com', status: 'Активно'},
    {id: '18', name: '192.168.6.3', target: 'proxy.dev', status: 'Неактивно'},
    {id: '19', name: '192.168.7.1', target: 'router.net', status: 'Активно'},
    {id: '20', name: '192.168.7.2', target: 'gateway.org', status: 'Активно'},
  ];

  #handleClick(event: MouseEvent) {
    const element = event.target as HTMLElement;
    const td = element.closest('td');
    const tr = td.closest('tr');

    if (!tr) {
      console.error(`Element of type ${tr.tagName} not found in table`);
      return;
    }

    const has_id = tr.hasAttribute('id');
    if (!has_id) {
      console.error(
        `Element of type ${tr.tagName} has no required associated id attribute`
      );
      return;
    }

    const child_elem = td.dataset.childElement;
    if (child_elem === 'button') {
      if (this.conn_at_launch_id === tr.id) {
        this.conn_at_launch_id = null;
      } else {
        this.conn_at_launch_id = tr.id;
      }
      return;
    } else if (tr) {
      const id = tr.id;
      console.log(`${id} === ${this.selected_row_id}`);
      if (this.selected_row_id === id) {
        tr.removeAttribute('selected');
        this.selected_row_id = null;
        this.dispatchEvent(
          new CustomEvent('row-deselected', {
            bubbles: true,
            composed: true,
          })
        );
      } else {
        this.shadowRoot
          .querySelectorAll('tr[selected]')
          .forEach((el) => el.removeAttribute('selected'));
        tr.setAttribute('selected', '');
        this.selected_row_id = tr.id;
        this.dispatchEvent(
          new CustomEvent('row-selected', {
            bubbles: true,
            composed: true,
          })
        );
      }
      return;
    }
  }

  // protected shouldUpdate(changedProperties: PropertyValues): boolean {
  //   return changedProperties.has('connections');
  // }

  render() {
    return html`
      <table class="wa-zebra-rows wa-hover-rows" @click=${this.#handleClick}>
        <caption>
          Заголовок таблицы
        </caption>
        <thead>
          <tr>
            <th scope="col">ID</th>
            <th scope="col">Название</th>
            <th scope="col">Цель</th>
            <th scope="col">Статус</th>
          </tr>
        </thead>
        <!--<tbody>
          <tr>
            <td>1</td>
            <td>192.168.1.1</td>
            <td>example.com</td>
            <td>Активно</td>
            <td style="text-align: center; color: gray;">
              <wa-icon name="star"></wa-icon>
            </td>
          </tr>
          <tr>
            <td>2</td>
            <td>192.168.2.2</td>
            <td>test.com</td>
            <td>Активно</td>
            <td>Активно</td>
          </tr>
          <tr>
            <td>2</td>
            <td>192.168.2.2</td>
            <td>test.com</td>
            <td>Активно</td>
            <td>Активно</td>
          </tr>
        </tbody>-->
        <tbody>
          ${this.connections.map((conn) => {
            const btn_pressed = this.conn_at_launch_id === conn.id;
            return html`
              <tr id=${conn.id}>
                <td>${conn.id}</td>
                <td>${conn.name}</td>
                <td>${conn.target}</td>
                <td>${conn.status}</td>
                <td data-child-element="button">
                  <!--<wa-icon name="star" variant="solid"></wa-icon>-->
                  <!--<wa-icon name="star" variant="solid"></wa-icon>-->
                  <wa-button
                    size="small"
                    appearance="plain"
                    variant="neutral"
                    aria-label="Connect by default"
                    aria-pressed=${btn_pressed}
                  >
                    <wa-icon
                      name=${btn_pressed ? 'link' : 'link-slash'}
                      family="duotone"
                      variant="regular"
                    ></wa-icon>
                  </wa-button>
                </td>
              </tr>
            `;
          })}
        </tbody>
      </table>
    `;
  }

  // _handleChange(e) {
  //   this.checked = e.target.checked;
  //   // Логика: localStorage.setItem('dbAutoConnect', this.checked);
  //   // Нет requestUpdate() — Lit auto-handles
  // }

  // Оптимизация: Рендер только при реальных изменениях
  // shouldUpdate(changedProps) {
  //   return (
  //     changedProps.has('checked') ||
  //     changedProps.has('label') ||
  //     changedProps.has('hintText')
  //   );
  // }
}
