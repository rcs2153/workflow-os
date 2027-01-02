# Native Python SDK (experimental)

Embed the canonical Rust kernel in a Python process. This package uses a PyO3
extension; it does not launch the Workflow OS CLI, a daemon, or a subprocess.

See [the SDK guide](../../docs/sdk/python.md) for installation, the supported
execution boundaries, callback registration, and approval behavior.

The CLI archive does not install this SDK. Try a [separately governed
type-export check](../../docs/sdk/python.md#after-scaffolding-a-second-local-action)
without an npm lockfile. Keep the CLI scaffold intact: these callbacks
cannot enforce its default profile.
