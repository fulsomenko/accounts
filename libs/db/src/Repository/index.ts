// Legacy repositories
export * from './Repository.js';
export * from './DeviceRepository.js';
export * from './DiagnosticsRepository.js';

// Repository interfaces (abstractions)
export * from './interfaces/index.js';

// In-memory implementations
export * from './memory/index.js';

// PostgreSQL implementations
export * from './postgres/index.js';

// Factory
export { StorageProviderFactory, type StorageProviderConfig } from './StorageProviderFactory.js';

