# #0001 Master screen: clicking Tambah while the list is still loading opens a form that closes itself when loading finishes, losing input.

- 2026-12-30T13:16:32Z `issue`: Master screen: clicking Tambah while the list is still loading opens a form that closes itself when loading finishes, losing input. [desktop/src/Master.tsx]
- 2026-12-30T13:17:01Z `fix`: Tambah is disabled while the list loads. Verified by the user/role and master UI end-to-end scenarios.
