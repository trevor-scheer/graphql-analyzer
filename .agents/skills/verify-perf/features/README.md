# Performance checks

Use the [shared runner](../SKILL.md#drive) with the same generated schema and input counts on both builds.

| Workload                | Timed work                              | Expected result                    |
| ----------------------- | --------------------------------------- | ---------------------------------- |
| [operations](eslint.md) | ESLint checks query files               | One deprecation per query          |
| [schema](eslint.md)     | ESLint checks the SDL file              | One missing deprecation reason     |
| [cli](cli.md)           | A fresh CLI checks the project          | Deprecations and one invalid field |
| [editor](editor.md)     | The IDE updates and validates one query | A field error appears and clears   |

Keep each workload's timings separate. Report untested paths explicitly.
