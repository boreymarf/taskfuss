import { defineConfig } from 'unocss'

// Docs: https://unocss.dev/guide/

export default defineConfig({
  theme: {
    colors: {
      /** Pure white in HSL. */
      white: 'hsl(0 0% 100%)',
      /** Pure red in HSL. */
      red: 'hsl(0 100% 50%)',
      /** Pure blue in HSL. */
      blue: 'hsl(240 100% 50%)',
    },
    spacing: {},
  },

  rules: [

    // -- Geometry --

    /** Padding scale: 1 unit = 0.25rem. */
    [/^p-(\d+(?:\.\d+)?)$/, ([, d]) => ({ padding: `${Number(d) / 4}rem` })],

    /** Margin scale: 1 unit = 0.25rem, supports negatives. */
    [/^m-(-?\d+(?:\.\d+)?)$/, ([, d]) => ({ margin: `${Number(d) / 4}rem` })],

    /** Square. */
    [/^sqr$/, () => ({ 'aspect-ratio': '1 / 1' })],

    // -- Color --

    /** Background color resolved from theme.colors. */
    [/^bg-([\w-]+)$/, ([, c], { theme }) => {
      const color = (theme.colors as Record<string, string> | undefined)?.[c]
      if (color) return { 'background-color': color }
    }],

    // -- Position

    /** Align items: items-start, items-end, items-center, items-baseline, items-stretch. */
    [/^items-(start|end|center|baseline|stretch)$/, ([, a]) => ({
      'align-items': a === 'start' ? 'flex-start' : a === 'end' ? 'flex-end' : a,
    })],

    /** Justify content: justify-start, justify-end, justify-center, justify-between, justify-around, justify-evenly, justify-stretch. */
    [/^justify-(start|end|center|between|around|evenly|stretch)$/, ([, a]) => ({
      'justify-content': a === 'start' ? 'flex-start' : a === 'end' ? 'flex-end' : a,
    })],

    // -- Flex --

    /** Flex container. */
    [/^flex$/, () => ({ display: 'flex' })],

    /** Flex direction: flex-row, flex-row-reverse, flex-col, flex-col-reverse. */
    [/^flex-(row|row-reverse|col|col-reverse)$/, ([, d]) => ({
      'flex-direction': d.replace(/^col/, 'column'),
    })],

    /** Flex grow: grow, grow-0, grow-<number>. */
    [/^grow(?:-(\d+))?$/, ([, d]) => ({ 'flex-grow': d === undefined ? 1 : Number(d) })],

    // -- Border --

    /** Border style: border-solid, border-dashed, border-dotted, border-double, border-none. */
    [/^border-(solid|dashed|dotted|double|none)$/, ([, s]) => ({ 'border-style': s })],

    /** Border color resolved from theme.colors. */
    [/^border-([\w-]+)$/, ([, c], { theme }) => {
      const color = (theme.colors as Record<string, string> | undefined)?.[c]
      if (color) return { 'border-color': color }
    }],

    /** Border width: border, border-0, border-2, border-4. No implicit style. */
    [/^border(?:-(\d+(?:\.\d+)?))?$/, ([, d]) => ({
      'border-width': `${d ?? 1}px`,
    })],

    /** Border radius in rem: rounded, rounded-0, rounded-0.5, rounded-2. */
    [/^rounded(?:-(\d+(?:\.\d+)?))?$/, ([, d]) => ({
      'border-radius': `${d ?? 0.25}rem`,
    })],


  ],

  shortcuts: {},
})
