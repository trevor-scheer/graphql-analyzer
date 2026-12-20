# LSP handler conventions

The synchronous `lsp-server` main loop owns `GlobalState`, `WorkspaceManager`, and
the `AnalysisHost` instances. Only the main thread mutates them. It takes read-only
`Analysis` snapshots for workers and processes results as `crossbeam-channel`
events. Never wait for worker results on the main thread. Native HTTP introspection
uses a dedicated thread with its own Tokio runtime.

- Put handlers in `src/handlers/` (`navigation`, `display`, `editing`, `document_sync`, `custom`).
- Register requests in `main_loop::handle_request` and notifications in `main_loop::handle_notification`.
- Advertise new capabilities in `build_server_capabilities` in `src/lib.rs`.
- Return `None` or an empty result for missing information when the protocol allows it.
- Preserve incremental document sync.

## Pick the right dispatcher

| Helper                       | When                                                                                            | Signature                                                            |
| ---------------------------- | ----------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `on_pool`                    | Read-only request keyed off a single URI (hover, completion, goto-def, references, ...)         | `fn(GlobalStateSnapshot, R::Params) -> R::Result` — runs on a worker |
| `on_main`                    | Request that needs `&mut GlobalState`, traverses all hosts, or has trivial cost (resolve, ping) | `fn(&mut GlobalState, R::Params) -> R::Result` — runs on main        |
| `NotificationDispatcher::on` | All notifications (`did_open`/`did_change`/`did_save`/`did_close`/`did_change_watched_files`)   | `fn(&mut GlobalState, N::Params)` — runs on main                     |

## Diagnostics

Dispatch diagnostic queries to the worker pool using the helpers on `GlobalState`.

- For `did_change`, use `spawn_diagnostics_for_uri`. It advances the URI's generation
  in `diagnostics_seq`. The main loop drops stale results when a newer edit arrives.
- For project-wide updates such as `did_save`, use `spawn_diagnostics_batch`.
  Batches skip the per-URI generation check.
- For `did_open`, publish diagnostics inline only when the file is new to the host.

## Cancellation

`main_loop::handle_request` inserts the request ID into `GlobalState::in_flight`.
Both ordinary responses and `$/cancelRequest` go through `GlobalState::respond`,
which removes the ID. `main_loop::handle_task` discards late responses for removed
IDs. Never send a response directly from a worker.
