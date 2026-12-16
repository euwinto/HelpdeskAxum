$ErrorActionPreference = 'Stop'
if ($env:PGSCHEMA -notmatch '^test_helpdesk_\d+$') {
    throw 'Setup browser hanya boleh berjalan pada schema tes terpisah.'
}
& "$PSScriptRoot/../run.ps1" migrate-ts
& "$PSScriptRoot/../run.ps1" migrate-knowledge
& "$PSScriptRoot/../run.ps1" migrate-tickets
if ($env:TEST_TS_REDESIGN -eq 'true') { & "$PSScriptRoot/../run.ps1" run --example seed_ts_ui }
& "$PSScriptRoot/../run.ps1"
