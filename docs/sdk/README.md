# SDK

- **Run a trusted local check:** [build the experimental Python SDK](python.md)
  from source. It embeds Rust Core without shelling out to the CLI. Start
  with the [type export or lockfile check](python.md#after-scaffolding-a-second-local-action).
  These use separate policies and state, not the default CLI scaffold profile.
- **Author contracts:** the [TypeScript SDK](../../packages/sdk-typescript/)
  supplies helpers compatible with the Rust core model. It is not a runtime.
- **Use the CLI without building an SDK:** follow the
  [installed CLI guide](../user-guide/agent-harness-quickstart.md).
