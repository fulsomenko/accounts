import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    projects: [
      'apps/*',
      'libs/*',
    ],
    coverage: {
      provider: 'istanbul',
      reportsDirectory: 'coverage',
    },
  },
})
