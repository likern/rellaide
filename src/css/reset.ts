import {css} from 'lit';

// Один раз парсится Lit, один stylesheet объект шарингится
export const borderBoxReset = css`
  *,
  *::before,
  *::after {
    box-sizing: border-box;
  }

  html,
  body {
    margin: 0;
    padding: 0;
    height: 100%;
    width: 100%;
  }
`;
