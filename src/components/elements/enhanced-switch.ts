import {LitElement, html, css, unsafeCSS} from 'lit';
import {customElement, property, state} from 'lit/decorators.js';
import type {PropertyValues, TemplateResult} from 'lit';

import '@awesome.me/webawesome/dist/components/icon/icon.js';
import '@awesome.me/webawesome/dist/components/switch/switch.js';

// @ts-ignore
import nativeCSS from '@awesome.me/webawesome/dist/styles/native.css?inline';

@customElement('enhanced-switch')
class EnhancedSwitch extends LitElement {
  static styles = [
    css`
      ${unsafeCSS(nativeCSS)},
    `,
    css`
      :host {
        display: block; /* Для контейнера */
        --wa-switch-width: 48px; /* Кастом размер */
        --wa-switch-height: 24px;
        --wa-switch-thumb-size: 20px;
        --on-color: #4caf50; /* Зеленый для on */
        --off-color: #757575; /* Серый для off */
        --transition-time: 0.15s ease; /* Smooth без нагрузки */
        font-family:
          'Roboto', sans-serif; /* Современный font для аккуратности */
      }

      .switch-row {
        display: flex;
        align-items: center; /* Вертикальное центрирование: текст не "вылезает" */
        gap: 12px; /* Пространство между элементами */
        padding: 8px 16px; /* Опрятные отступы */
        border-radius: 8px; /* Мягкие углы для красоты */
        background: var(--wa-surface-bg, #f9f9f9); /* Темы light/dark */
        contain: content; /* Изоляция reflow для perf */
        line-height: 1.3; /* Fix для заглавных букв в кириллице */
      }

      wa-switch {
        flex-shrink: 0; /* Switch не сжимается */
      }

      .label-text {
        flex: 1; /* Занимает пространство */
        font-size: 14px;
        color: var(--wa-text-color);
      }

      .icon {
        font-size: 18px; /* Размер иконки */
        color: var(--off-color);
        transition: color var(--transition-time);
      }

      /* Динамика цвета иконки */
      :host([checked]) .icon {
        color: var(--on-color);
      }

      /* Стилизация switch через parts */
      wa-switch::part(control) {
        background: var(--off-color);
        transition: background var(--transition-time);
      }
      wa-switch::part(thumb) {
        background: #fff;
        box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2); /* Тень для глубины */
      }
      :host([checked]) wa-switch::part(control) {
        background: var(--on-color);
      }
      .hint {
        font-size: 12px;
        color: var(--wa-hint-color, #757575);
        margin-top: 4px; /* Multi-line support */
      }
      .icon-cell {
        display: flex;
        align-items: center; /* вертикальное центрирование */
        justify-content: center; /* горизонтальное центрирование */
        height: 100%;
        text-align: center; /* fallback для старых браузеров */
      }
    `,
  ];

  @property({type: Boolean, reflect: true}) accessor checked = false; // Reflect для aria-checked и стилей
  @property({type: String}) accessor label =
    'Автоматически подключаться при запуске';
  @property({type: String}) accessor hintText =
    'Это подключит базу данных сразу после старта приложения (рекомендуется для продакшена).';

  @state()
  accessor selectedId: string | null = null;

  private connections = [
    {id: '1', name: '192.168.1.1', target: 'example.com', status: 'Активно'},
    {id: '2', name: '192.168.2.2', target: 'test.com', status: 'Активно'},
  ];

  private toggleFavorite(id: string) {
    console.log('toggleFavorite', id);
    console.log('selectedId before', this.selectedId);
    this.selectedId = this.selectedId === id ? null : id;
    console.log('selectedId after', this.selectedId);
    // Здесь можно отправить запрос на сервер, сохранить в localStorage и т.д.
  }

  render() {
    return html`
      <table class="wa-zebra-rows wa-hover-rows">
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
          ${this.connections.map(
            (conn) => html`
              <tr>
                <td>${conn.id}</td>
                <td>${conn.name}</td>
                <td>${conn.target}</td>
                <td>${conn.status}</td>
                <td
                  class="star-cell ${this.selectedId === conn.id
                    ? 'selected'
                    : ''}"
                  @click=${() => this.toggleFavorite(conn.id)}
                  role="button"
                  tabindex="0"
                  aria-pressed=${this.selectedId === conn.id ? 'true' : 'false'}
                  aria-label="Добавить/убрать из избранного"
                >
                  <wa-icon name="star" variant="solid"></wa-icon>
                </td>
              </tr>
            `
          )}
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
