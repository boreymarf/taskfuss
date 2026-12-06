import { defineConfig, presetWind3, transformerDirectives } from 'unocss'

export default defineConfig({
  presets: [
    presetWind3(),
  ],
  transformers: [transformerDirectives()],
  theme: {
    colors: {
      white: 'hsl(0 0% 100%)',
      black: 'hsl(0 0% 0%)',
      gray: 'hsl(0 0% 45%)',          
      'light-gray': 'hsl(0 0% 90%)', 
      red:   'hsl(0 100% 50%)',
      blue:  'hsl(240 100% 50%)',
    },
  },
  rules: [
    [/^bg-hsl-(\d+)-(\d+)-(\d+)$/, ([, h, s, l]) => ({
      'background-color': `hsl(${h} ${s}% ${l}%)`,
    })],
  ],
})