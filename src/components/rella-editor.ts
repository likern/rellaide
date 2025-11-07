import {unsafeCSS, type CSSResultGroup} from 'lit';
import {LitElement, css, html} from 'lit';
import {customElement, property} from 'lit/decorators.js';

import * as monaco from 'monaco-editor';
// @ts-ignore
import monacoStyles from 'monaco-editor/min/vs/editor/editor.main.css?inline';

@customElement('rella-editor')
export class RellaEditor extends LitElement {
  static styles?: CSSResultGroup = [
    css`
      :host {
        display: block;
        width: 100%;
        height: 500px;
      }
      #editor-container {
        width: 100%;
        height: 100%;
        border: 1px solid grey;
      }
    `,
    ,
    css`
      ${unsafeCSS(monacoStyles)},
    `,
  ];

  private editor: monaco.editor.IStandaloneCodeEditor | undefined;

  firstUpdated() {
    this.initializeEditor();

    const editorContainer = this.renderRoot.querySelector(
      '#editor-container'
    ) as HTMLElement;
    if (editorContainer) {
      this.editor = monaco.editor.create(editorContainer, {
        value: [
          'function x(): number {',
          '  console.log("Hello world!");',
          '  return 1;',
          '}',
          'x();',
        ].join('\n'),
        language: 'typescript',
        theme: 'vs-light',
        automaticLayout: true,
        wordWrap: 'bounded',
        wrappingIndent: 'indent',
        scrollBeyondLastLine: false,
        minimap: {enabled: false},
        scrollbar: {
          vertical: 'auto', // Скролл только если код не помещается
          horizontal: 'auto',
        },
      });
    } else {
      console.error('Контейнер для редактора не найден');
    }
  }

  private initializeEditor() {
    self.MonacoEnvironment = {
      getWorker: function (moduleId, label) {
        if (label === 'json') {
          return new Worker(
            new URL(
              'monaco-editor/esm/vs/language/json/json.worker',
              import.meta.url
            ),
            {type: 'module'}
          );
        }
        if (label === 'css' || label === 'scss' || label === 'less') {
          return new Worker(
            new URL(
              'monaco-editor/esm/vs/language/css/css.worker',
              import.meta.url
            ),
            {type: 'module'}
          );
        }
        if (label === 'html' || label === 'handlebars' || label === 'razor') {
          return new Worker(
            new URL(
              'monaco-editor/esm/vs/language/html/html.worker',
              import.meta.url
            ),
            {type: 'module'}
          );
        }
        if (label === 'typescript' || label === 'javascript') {
          return new Worker(
            new URL(
              'monaco-editor/esm/vs/language/typescript/ts.worker',
              import.meta.url
            ),
            {type: 'module'}
          );
        }
        return new Worker(
          new URL('monaco-editor/esm/vs/editor/editor.worker', import.meta.url),
          {type: 'module'}
        );
      },
    };
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this.editor) {
      this.editor.dispose();
    }
  }

  render() {
    return html`<div id="editor-container" />`;
  }
}
