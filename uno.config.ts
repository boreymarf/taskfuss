import { defineConfig, presetWind3 } from 'unocss'

export default defineConfig({
  presets: [
    presetWind3(),
  ],
  theme: {
    colors: {
      white: 'hsl(0 0% 100%)',
      red:   'hsl(0 100% 50%)',
      blue:  'hsl(240 100% 50%)',
    },
  },
  rules: [
    [/^sqr$/, () => ({ 'aspect-ratio': '1 / 1' })],
  ],
})