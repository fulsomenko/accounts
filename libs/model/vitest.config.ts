import { defineProject } from 'vitest/config'

export default defineProject({
  test: {
    name: 'model',
    include: [
      'src/**/*.{test,spec}.{js,ts}',
      '__tests__/**/*.{js,ts}'
    ],
    globals: true,
    environment: 'node',
  }
})
