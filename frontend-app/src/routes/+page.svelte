<script lang="ts" module>
  import * as infns from "$lib/infns.js";
  import type WitWorld from "$lib/wit/wit";
  
  const loadComponent = async (name: string) => {
    const mod: typeof WitWorld = await import(/* @vite-ignore */ `/wasm/${name}.js?url`);

    const loadWasmComponent = async (path: string) => {
      return await WebAssembly.compileStreaming(fetch(`/wasm/${path}`))
    };

    const mod_inst = await mod.instantiate(
      loadWasmComponent,
      {
        /* @ts-ignore: jco includes the version in the ImportObject, but not in the import itself. */
        "test:wasmtest/infns": infns
      }
    );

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
</script>

{#await loadComponent("component1")}
  <p>Waiting for Component 1</p>
{:then value}
  <code>Component 1: { JSON.stringify(value, null, 2) }</code>
{:catch error}
  <p>Error (component 1): {error}</p>
{/await}

<hr />

{#await loadComponent("component2")}
  <p>Waiting for Component 2</p>
{:then value}
  <code>Component 2: { JSON.stringify(value, null, 2) }</code>
{:catch error}
  <p>Error (component 2): {error}</p>
{/await}
