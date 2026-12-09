// Typed wrappers around the Tauri commands in `src-tauri/src/commands/`.
// Every command returns `Result<T, String>` in Rust, so a failure arrives here
// as a rejected promise whose reason is a readable message.

export * from './app';
export * from './blocking';
export * from './data';
export * from './device';
export * from './focus';
export * from './inbox';
export * from './notes';
export * from './planning';
export * from './projects';
export * from './settings';
export * from './tasks';
