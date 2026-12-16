module.exports = {
  testDir: './tests',
  timeout: 60000,
  workers: 1,
  fullyParallel: false,
  use: {
    baseURL: 'http://127.0.0.1:3101',
    browserName: 'chromium',
    headless: true,
    channel: process.env.PLAYWRIGHT_CHANNEL || undefined,
    trace: 'retain-on-failure',
  },
  outputDir: '.local/test-results',
  reporter: [['list']],
  webServer: [{
    command: process.platform === 'win32'
      ? 'powershell -NoProfile -ExecutionPolicy Bypass -File ./tests/start-server.ps1'
      : 'cargo run -- --migrate-ts && cargo run -- --migrate-knowledge && cargo run -- --migrate-tickets && ' + (process.env.TEST_TS_REDESIGN === 'true' ? 'cargo run --example seed_ts_ui && ' : '') + 'cargo run',
    url: 'http://127.0.0.1:3101/login',
    reuseExistingServer: false,
    timeout: Number(process.env.PW_SERVER_TIMEOUT_MS || 180000),
    env: {
      APP_ADDR: '127.0.0.1:3101',
      PGSCHEMA: `test_helpdesk_${Date.now()}`,
      ADMIN_EMAIL: 'admin@example.test',
      ADMIN_PASSWORD: 'Admin-e2e-password!42',
      COOKIE_SECURE: 'false',
    },
  }],
};
