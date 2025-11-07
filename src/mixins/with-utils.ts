import {LitElement, type CSSResultGroup} from 'lit';
import {css, unsafeCSS} from 'lit';
// @ts-ignore
import utils from '@awesome.me/webawesome/dist/styles/utilities.css?inline';

type Constructor<T = {}> = new (...args: any[]) => T;

export const WithUtils = <Base extends Constructor<LitElement>>(
  superClass: Base
) => {
  class WithUtilsClass extends superClass {
    static get styles(): CSSResultGroup {
      // Безопасный доступ к super.styles (TS теперь знает, что super — класс с LitElement API)
      // @ts-ignore
      const superStyles = super.styles || [];
      return [
        ...(Array.isArray(superStyles) ? superStyles : [superStyles]),
        css`
          ${unsafeCSS(utils)}
        `,
      ];
    }
  }

  return WithUtilsClass as Base;
};
