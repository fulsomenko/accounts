# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Structure

This is a monorepo for a curling game built with:
- **Client**: Preact + Vite frontend with WebGL rendering using `@a-lib/gl` and `@a-lib/ui`
- **Server**: Express.js backend with Socket.IO support
- **Model**: Shared game logic and abstractions

The project uses:
- **pnpm** for package management with workspaces
- **Turbo** for build orchestration
- **TypeScript** throughout
- **Vitest** for testing
- **Nix** for development environment (flake.nix, shell.nix, *.nix files)

## Common Commands

### Development
- `pnpm dev` - Start all development servers (uses Turbo)
- `pnpm -F @curling/client dev` - Start only client dev server (http://localhost:5173)
- `pnpm -F @curling/server dev` - Start only server dev server (port 3000)

### Building
- `pnpm -F @curling/client build` - Build client for production
- `pnpm -F @curling/server build` - Build server (TypeScript compilation)
- `pnpm -F @curling/model build` - Build shared model library

### Type Checking
- `pnpm -F @curling/client check-types` - Check TypeScript in client
- `pnpm -F @curling/server lint` - Lint and type check server

### Testing
- `pnpm test` - Run all tests (root level Vitest)
- `pnpm -F @curling/model test` - Run model tests
- `pnpm test:ui` - Run tests with UI
- `pnpm test:coverage` - Run tests with coverage

## Development Environment

The project uses Nix for reproducible development environments. Run `nix develop` or use the provided shell.nix for consistent tooling.

## Software Engineering Standards

When writing code, follow these professional software engineering principles and practices:

# Software Engineering Guidelines

## Core Principles

### SOLID Principles
- **Single Responsibility Principle**: Each class/module should have one reason to change. Design focused, cohesive units.
- **Open/Closed Principle**: Software entities should be open for extension, closed for modification. Favor composition and interfaces.
- **Liskov Substitution Principle**: Derived classes must be substitutable for their base classes without breaking functionality.
- **Interface Segregation Principle**: Clients shouldn't depend on interfaces they don't use. Keep interfaces minimal and focused.
- **Dependency Inversion Principle**: Depend on abstractions, not concretions. High-level modules shouldn't depend on low-level modules.

### Additional Core Principles
- **DRY (Don't Repeat Yourself)**: Extract common functionality into reusable components
- **YAGNI (You Aren't Gonna Need It)**: Don't implement features until they're actually required
- **KISS (Keep It Simple, Stupid)**: Favor simple, readable solutions over clever complexity
- **Composition over Inheritance**: Prefer object composition to class inheritance
- **Fail Fast**: Validate inputs early and throw meaningful exceptions

## Code Quality Standards

### Naming Conventions
- Use intention-revealing names that explain purpose, not implementation
- Functions/methods should be verbs, classes should be nouns
- Avoid abbreviations and mental mapping
- Use searchable names for important concepts

### Function Design
- Functions should be small (typically 10-20 lines max)
- Functions should do one thing well
- Use descriptive parameter names and limit parameter count (max 3-4)
- Avoid output parameters; return values instead
- Minimize nesting levels (max 2-3 levels)

### Error Handling
- Use exceptions for exceptional cases, return codes for expected failures
- Provide meaningful error messages with context
- Don't ignore caught exceptions
- Clean up resources in finally blocks or use try-with-resources

### Comments and Documentation
- Code should be self-documenting; comments explain "why," not "what"
- Write comments for complex business logic and architectural decisions
- Keep comments up-to-date with code changes
- Document public APIs thoroughly

## Architecture and Design Patterns

### Recommended Patterns
- **Repository Pattern**: Abstract data access logic
- **Strategy Pattern**: Encapsulate algorithms and make them interchangeable
- **Observer Pattern**: Implement event-driven architectures
- **Factory Pattern**: Create objects without specifying exact classes
- **Decorator Pattern**: Add behavior without altering structure

### Architectural Considerations
- Separate concerns into distinct layers (presentation, business logic, data access)
- Use dependency injection for loose coupling
- Design for testability from the start
- Consider scalability and performance implications
- Plan for failure and implement graceful degradation

## Testing Philosophy
- Write tests first (TDD) or immediately after implementation
- Aim for high test coverage (80%+) but focus on critical paths
- Unit tests should be fast, isolated, repeatable, self-validating, and timely (FIRST)
- Use descriptive test names that explain the scenario and expected outcome
- Test behavior, not implementation details

## Performance and Optimization
- Measure before optimizing (avoid premature optimization)
- Choose appropriate data structures and algorithms
- Consider time and space complexity
- Implement caching strategies where appropriate
- Profile and monitor production performance

## Security Considerations
- Validate all inputs and sanitize outputs
- Use parameterized queries to prevent SQL injection
- Implement proper authentication and authorization
- Handle sensitive data appropriately (encryption, secure storage)
- Keep dependencies updated and scan for vulnerabilities

## Code Review Guidelines
- Review for correctness, maintainability, and adherence to standards
- Look for potential security vulnerabilities
- Ensure adequate test coverage
- Check for proper error handling
- Verify documentation is complete and accurate

When writing code, always consider the long-term maintainability and the developers who will work with this code in the future. Write code that tells a story and makes the business logic clear to readers.

# TypeScript & ESM Style Guidelines

## Module System & Imports/Exports

### ESM Syntax with File Extensions
- Always use `.js` extensions in import/export statements (TypeScript will resolve to `.ts` files)
- Use explicit file extensions for better compatibility with Node.js ESM and bundlers

```typescript
// ✅ Correct - with .js extension
import { UserService } from './services/user-service.js';
import type { User } from './types/user.js';

// ❌ Incorrect - no extension
import { UserService } from './services/user-service';
```

### Barrel Exports Pattern
- Create `index.ts` files to aggregate exports from a directory
- Use barrel exports to provide clean, organized APIs
- Re-export types and runtime code appropriately

```typescript
// src/services/index.ts - Barrel export
export { UserService } from './user-service.js';
export { AuthService } from './auth-service.js';
export { EmailService } from './email-service.js';

// Types barrel (src/types/index.ts)
export type { User } from './user.js';
export type { AuthToken } from './auth.js';
export type { EmailConfig } from './email.js';

// Usage
import { UserService, AuthService } from './services/index.js';
import type { User, AuthToken } from './types/index.js';
```

### Import Organization
- Group imports in this order: external libraries, internal modules, types
- Use type-only imports for types to improve tree-shaking

```typescript
// ✅ Well-organized imports
import express from 'express';
import { z } from 'zod';

import { UserService } from './services/user-service.js';
import { validateRequest } from './middleware/validation.js';

import type { Request, Response } from 'express';
import type { User } from './types/user.js';
```

## TypeScript-Specific Conventions

### Type Definitions
- Use `interface` for object shapes that might be extended
- Use `type` for unions, primitives, computed types, and complex type operations
- Prefix interfaces with `I` only when there's ambiguity with classes

```typescript
// ✅ Interface for extensible object shapes
interface User {
  id: string;
  name: string;
  email: string;
}

interface Admin extends User {
  permissions: string[];
}

// ✅ Type for unions and computed types
type Status = 'pending' | 'approved' | 'rejected';
type UserKeys = keyof User;
type PartialUser = Partial<User>;
```

### Generics and Utility Types
- Use meaningful generic parameter names beyond `T`
- Leverage TypeScript utility types effectively
- Constrain generics when appropriate

## File and Directory Organization

### File Naming Conventions
- Use kebab-case for file names: `user-service.ts`, `email-validator.ts`
- Use PascalCase for interface/class/component files when appropriate: `UserService.ts`
- Add descriptive suffixes: `.service.ts`, `.repository.ts`, `.types.ts`, `.utils.ts`

### Template Literal Types
```typescript
// ✅ Leverage template literal types
type EventName = `user:${'created' | 'updated' | 'deleted'}`;
type ApiEndpoint = `/api/v1/${string}`;
```

### Const Assertions
```typescript
// ✅ Use const assertions for immutable data
const USER_ROLES = ['admin', 'user', 'guest'] as const;
type UserRole = typeof USER_ROLES[number]; // 'admin' | 'user' | 'guest'
```

## Package.json Configuration
```json
{
  "type": "module",
  "scripts": {
    "build": "tsc",
    "dev": "tsx watch src/index.ts"
  }
}
```

## TSConfig.json Recommendations
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": false,
    "noEmit": false,
    "strict": true,
    "exactOptionalPropertyTypes": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noImplicitOverride": true
  }
}
```

#### Database Layer Rules
- Use snake_case for database column names, camelCase for TypeScript
- Always validate data at the database boundary
- Implement proper connection pooling and transaction handling
- Keep database-specific logic isolated from business logic

#### API Layer Rules
- Use HTTP status codes correctly and consistently
- Implement proper request validation and error handling
- Version your APIs (`/api/v1/`, `/api/v2/`)
- Document APIs with OpenAPI/Swagger specifications
- Transform dates to ISO strings in responses

#### Client Layer Rules
- Handle loading states and error conditions gracefully
- Implement proper caching strategies for API calls
- Use type-safe API clients
- Separate concerns between data fetching and UI components

#### Model Layer Rules
- Keep models pure and free of side effects
- Include domain validation logic
- Use readonly properties where appropriate
- Define clear interfaces between layers

## Code Quality Rules
- Always use strict TypeScript settings
- Prefer `unknown` over `any` when type is truly unknown
- Use type guards and narrowing instead of type assertions
- Implement proper null/undefined checking
- Use readonly for immutable data structures
- Leverage discriminated unions for state management
- Maintain clear separation of concerns between layers
- Use dependency injection for testability and flexibility

# Package-Level Architecture Guidelines

## Core Principle: Package-First Design

All separation of concerns must happen at the **package level**. Each package should be:
- **Self-contained**: All functionality for a specific concern lives within one package
- **Independently deployable**: Can be published as standalone NPM modules
- **Loosely coupled**: Minimal dependencies between packages
- **Highly cohesive**: All code within a package serves the same business purpose

## Monorepo Structure

### Directory Structure
```
monorepo/
├── libs/                    # Reusable packages
│   ├── model/                 # @namespace/model
│   │   ├── package.json
│   │   ├── src/
│   │   │   ├── user/
│   │   │   ├── order/
│   │   │   ├── product/
│   │   │   └── index.ts
│   │   └── dist/
│   ├── db/               # @namespace/db
│   │   ├── package.json
│   │   ├── src/
│   │   │   ├── repositories/
│   │   │   ├── schemas/
│   │   │   ├── migrations/
│   │   │   ├── connection/
│   │   │   └── index.ts
│   │   └── dist/
│   └── ui/         # @namespace/ui
│       ├── package.json
│       ├── src/
│       │   ├── components/
│       │   ├── hooks/
│       │   ├── styles/
│       │   └── index.ts
│       └── dist/
└── apps/                      # Applications
    ├── server/            # Backend API application
    │   ├── package.json
    │   ├── src/
    │   │   ├── routes/
    │   │   ├── controllers/
    │   │   ├── middleware/
    │   │   └── main.ts
    │   └── dist/
    ├── client/              # Frontend web application
    │   ├── package.json
    │   ├── src/
    │   │   ├── pages/
    │   │   ├── components/
    │   │   └── main.tsx
    │   └── dist/
    └── admin-dashboard/      # Admin application
        ├── package.json
        └── src/
```

## Package Design Rules

### Dependency Management Principle
**Default approach: Use established core dependencies and implement custom utilities when needed.**

- **Core Dependencies**: Use the already established tech stack (see project structure)
- **Additional Dependencies**: Only add new external packages when explicitly needed and approved
- **Custom Utilities**: Implement application-specific functionality in-house
- **Rationale**: Maintain control over codebase while leveraging proven libraries

### Circular Dependency Prevention
- Libraries can only depend on libraries "below" them in the dependency hierarchy
- Use dependency inversion for cross-cutting concerns
- Extract shared interfaces to core library when needed

### Library Interface Rules
- Each library should expose a clean, minimal public API
- Use barrel exports (`index.ts`) to control what's exposed
- Provide multiple export paths for different use cases
- Keep internal implementation details private

### Testing Strategy
- Each library should be independently testable using **Vitest**
- Unit tests within each library using Vitest's built-in assertion methods
- Integration tests at the application level
- Shared test utilities in dedicated tools library

#### Vitest Configuration Example

```typescript
// vitest.config.ts
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    globals: true,
    environment: 'node',
    include: ['**/*.{test,spec}.{js,ts,jsx,tsx}'],
    exclude: ['node_modules', 'dist'],
  },
});
```

This package-first architecture ensures clean separation of concerns, independent deployability, and maximum reusability across different applications and contexts.

## Instructions for Code Generation
- Always apply these principles when creating code solutions
- Explain your design decisions when they relate to these principles  
- Point out when you're making trade-offs between competing principles
- Suggest refactoring opportunities when reviewing existing code
- Ask clarifying questions about architectural preferences when relevant

