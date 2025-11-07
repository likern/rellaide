import type {RsbuildPlugin} from '@rsbuild/core';

export type PluginFooOptions = {
  message?: string;
};

export const pluginFoo = (options: PluginFooOptions = {}): RsbuildPlugin => ({
  name: 'plugin-foo',

  setup(api) {
    api.onAfterStartDevServer(() => {
      const msg = options.message || 'ATATATATATATATATATATATATATATATATATATAT!';
      console.debug(msg);
    });
  },
});
