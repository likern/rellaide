import './css/reset.css';
import '@rella/css';

import {setKitCode} from '@awesome.me/webawesome/dist/webawesome.loader.js';
setKitCode('208c21c333');

import {defineCustomElements} from '@revolist/revogrid/loader';
defineCustomElements();

// <script
//   src="https://cdn.jsdelivr.net/npm/@tabler/core@1.4.0/dist/js/tabler.min.js">
// </script>
// import '@tabler/core/dist/js/tabler.esm.js';
// import '@tabler/core/dist/css/tabler.css';

// import '@awesome.me/webawesome/dist/webawesome.js';
//
// src/index.ts (или entry)
import '@awesome.me/webawesome/dist/styles/native.css';
import '@awesome.me/webawesome/dist/styles/webawesome.css';
import '@awesome.me/webawesome/dist/styles/themes/default.css';

// <script type="module">
//   import { setKitCode } from 'https://cdn.jsdelivr.net/npm/@awesome.me/webawesome@3.0.0/dist-cdn/webawesome.loader.js';
//   setKitCode('YOUR_KIT_CODE_HERE');
// </script>

// import '@awesome.me/webawesome/dist/components/button/button.js';
// import '@awesome.me/webawesome/dist/components/icon/icon.js';
// import '@awesome.me/webawesome/dist/components/divider/divider.js';

import './components';

// import * as monaco from 'monaco-editor';
// //import 'monaco-editor/esm/vs/editor/editor.main.css';
// import 'monaco-editor/min/vs/editor/editor.main.css';
// // @ts-ignore
// // Определяем MonacoEnvironment глобально, чтобы Webpack/Rsbuild мог его подхватить
// self.MonacoEnvironment = {
//   getWorkerUrl: function (_moduleId: string, label: string) {
//     if (label === 'json') {
//       return './json.worker.bundle.js';
//     }
//     if (label === 'css' || label === 'scss' || label === 'less') {
//       return './css.worker.bundle.js';
//     }
//     if (label === 'html' || label === 'handlebars' || label === 'razor') {
//       return './html.worker.bundle.js';
//     }
//     if (label === 'typescript' || label === 'javascript') {
//       return './ts.worker.bundle.js';
//     }
//     return './editor.worker.bundle.js';
//   },
// };

// const editorContainer = document.getElementById('editor-container');

// if (editorContainer) {
//   monaco.editor.create(editorContainer, {
//     value: [
//       'function x(): number {',
//       '  console.log("Hello world!");',
//       '  return 1;',
//       '}',
//       'x();',
//     ].join('\n'),
//     language: 'typescript',
//     theme: 'vs-dark', // Или 'vs-light'
//   });
// } else {
//   console.error('Контейнер для редактора не найден');
// }
// import './components';
// import ' /dist/styles/webawesome.css';
//<link rel="stylesheet" href="/dist/styles/webawesome.css" />

// defineCustomElements function can be used to quickly define all RevoGrid components in a project on the custom elements registry.
