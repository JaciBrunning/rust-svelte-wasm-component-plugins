Rust + Svelte WASM Components Plugin System - Example
====

This project is an integrated example for using WASM components in a plugin-style architecture, utilising Svelte as the frontend (host) and Rust as the plugin language (guest).

Although this project has chosen Rust + Svelte, you can conceivably use anything that can target or understand WASM, including, including plugins written in Rust, Javascript, Go, etc and a browser-based host (like Svelte or React) or a host utilising another WASM runtime like Rust's `wasmtime`.

The key to this project is [WASM components](https://component-model.bytecodealliance.org/) which aims to create interop between languages that target or load WASM without needing the browser-specific bindings of `wasm-bindgen` and the like.

The `wit/world.wit` file contains the interfaces that allow the host and guest to call each other, including some resources that behave as object/struct instances. This is converted to Rust traits using `wit-bindgen`, which are then wrapped up with `wasm-tools` (into components) and `jco` (which generates the javascript wrapping components to make it loadable in the browser). Specific build steps are in `build.sh` and `build.ps1`.

## Running the Example
1. Build the project with `./build.sh` or `./build.ps1`
  - You will need Rust installed with the `wasm32-unknown-unknown` target (via `rustup target add wasm32-unknown-unknown`), wasm-tools (via `cargo install wasm-tools`), and `npx` via Node.
2. Run the frontend application with `npm run dev` (in the `frontend-app` directory).

## Example Architecture
The basic plugin architecture uses a few structures:
- `infns` - functions imported from the host. This can be whatever you want, but for the example we have a mock query function.
- `pluginset` - the top-level collection of plugins available from this component. This component plugin architecture allows multiple plugins from a single component to make development more ergonomic.
- `pluginset/plugin-kind` - a struct/object representing a single kind/type of plugin. This includes a factory method `create()` for creating a new instance of that plugin.
  - You could modify this architecture to create plugins by name in `pluginset`, but `plugin-kind` allows you to wrap up more complex instantiation logic.
- `pluginset/plugin` - a constructed plugin itself, which has a basic test method `invoke(string) -> result<string, error>` on it.

## Rust Guests
Two Rust guests are provided - `component1` and `component2`. These are both identical, containing a single plugin for testing with the only difference being the name of that plugin and how it prints. 

Each component implements the `PluginSetComponent` and a collection of other structures for dealing with `plugin-kind` and `plugin` loading.

I would recommend pulling a lot of the boilerplate into a library crate if you plan on making a lot of components. 

### Gotchas
When working with multiple polymorphic plugins in a single component, it can be tempting to use the following `impl` for `PluginSetComponent`:

```rust
// This won't work

struct PluginSetComponent;

impl ps::Guest for PluginSetComponent {
    type Plugin = Box<dyn ps::GuestPlugin>;
    type PluginKind = Box<dyn ps::GuestPluginKind>;
    
    fn kinds() -> Vec<ps::PluginKind> {
        /* ... */
    }
}
```

Although `kinds()` returns a collection of erased `ps::PluginKind`s (i.e. handles), the associated types `Plugin` and `PluginKind` _must_ reference a concrete, non-dyn-boxed type. These associated types are used in the WASM components/WIT ABI to lookup functions, and so you'll hit exceptions in the host if you try to use Boxes.

The escape hatch we use for this is to have a wrapper around `Box<dyn ps::GuestPlugin>` that proxies its functions:

```rust
struct DynamicPluginKind(Box<dyn ps::GuestPluginKind>);

impl ps::GuestPluginKind for DynamicPluginKind {
    fn id(&self) -> String {
        self.0.id()
    }

    fn create(&self) -> ps::Plugin {
        self.0.create()
    }
}

// ...

struct PluginSetComponent;

impl ps::Guest for PluginSetComponent {
    type Plugin = DynamicPlugin;
    type PluginKind = DynamicPluginKind;
    
    fn kinds() -> Vec<ps::PluginKind> {
        // ...
    }
}
```

## Svelte/TypeScript Host
The TypeScript host simply loads the module through dynamic imports. For the example, we load these straight from the `static/wasm` folder of the application however you can also load these from a remote target if desired (be sure to take into account security concerns as this is functionally equivalent to `eval()`'ing from a remote server).

`jco` additionally generates a typescript module definition based on the `.wit` that provides us with type hints without having to load individual components.

###  Transpiling Guests
To make the guests loadable in the browser-based host, we have to transpile the WASM modules to include the javascript wrapping. We do this using `jco` with the `async` instanatiation type.

The `async` instantiation type makes the wasm module / component instantiation non-global, allowing us more control over the environment (including loading of other functions) and ties in neatly with Svelte's async components.

```typescript
const loadComponent = async (name: string) => {
  // You can import this from a remote target if desired.
  const mod: typeof WitWorld = await import(/* @vite-ignore */ `/wasm/${name}.js?url`);

  const loadWasmComponent = async (path: string) => {
    // You can replace this with a remote target fetch if desired.
    return await WebAssembly.compileStreaming(fetch(`/wasm/${path}`))
  };

  const mod_inst = await mod.instantiate(
    loadWasmComponent,
    {
      // Import rewrites allow us to define host functions from packages instead of architecting a whole new WASM component.

      /* @ts-ignore: jco includes the version in the ImportObject, but not in the import itself. */
      "test:wasmtest/infns": infns
    }
  );

  // Just some testing to prove it works
  const kinds = mod_inst.pluginset.kinds();

  let results: any = {};

  for (const kind of kinds) {
    const plugin = kind.create();
    const result = plugin.invoke("test");

    results[kind.id()] = {
      "module": name,
      "result": result
    }
  }

  return results;
};

// e.g. const result = await loadComponent("component1");
```

