$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$header = @'
-- IT Helpdesk: fondasi master user, role, menu, izin dan sesi.
-- Jalankan seluruh script ini dari koneksi ke database "Helpdesk".
-- Tidak menghapus tabel atau data yang sudah ada.
-- Role dan menu awal dibuat; akun admin dibuat oleh bootstrap aplikasi.
BEGIN;
CREATE SCHEMA IF NOT EXISTS helpdesk;
SET LOCAL search_path TO helpdesk, pg_catalog;

'@
$ddl = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/001_initial.sql') -Raw
$seed = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/002_seed.sql') -Raw
$records = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/004_helpdesk_records.sql') -Raw
$knowledge = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/005_knowledge.sql') -Raw
$tickets = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/006_ticket_workflow.sql') -Raw
$userOrganization = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/012_user_organization.sql') -Raw
$masters = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/013_organization_masters.sql') -Raw
$divisionApproval = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/014_division_approval.sql') -Raw
$managerApproval = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/015_manager_approval_queue.sql') -Raw
$approvalRoleNames = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/016_approval_role_names.sql') -Raw
$ticketNotes = Get-Content -LiteralPath (Join-Path $projectRoot 'migrations/017_ticket_ts_notes.sql') -Raw
$outputPath = Join-Path $projectRoot 'sql/02_helpdesk_schema.sql'
$sql = $header + "`n" + $ddl + "`n" + $seed + "`n" + $records + "`n" + $knowledge + "`n" + $approvalRoleNames + "`n" + $tickets + "`n" + $userOrganization + "`n" + $masters + "`n" + $divisionApproval + "`n" + $managerApproval + "`n" + $ticketNotes + "`nCOMMIT;`n"
[System.IO.File]::WriteAllText($outputPath,$sql,[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/04_master_aplikasi_ts_helpdesk.sql'),"-- Jalankan seluruh script pada database Helpdesk. Tidak menghapus data lama.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $records + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
Write-Output 'SQL schema diekspor ke sql/02_helpdesk_schema.sql'
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/05_knowledge.sql'),"-- Database Helpdesk. Jalankan SQL 04 lebih dahulu jika Master Aplikasi belum ada.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $knowledge + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/06_ticket_workflow.sql'),"-- Database Helpdesk. Master Aplikasi (SQL 04) harus sudah ada. Tidak menghapus data lama.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $approvalRoleNames + "`n" + $tickets + "`n" + $userOrganization + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/12_user_organization.sql'),"-- Database Helpdesk.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $userOrganization + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/13_organization_and_approval.sql'),"-- Database Helpdesk. Jalankan setelah modul tiket (SQL 06).`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $masters + "`n" + $divisionApproval + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/15_manager_approval_queue.sql'),"-- Database Helpdesk. Jalankan setelah SQL organisasi dan approval.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $managerApproval + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/16_approval_role_names.sql'),"-- Database Helpdesk.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $approvalRoleNames + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText((Join-Path $projectRoot 'sql/17_ticket_ts_notes.sql'),"-- Database Helpdesk. Jalankan setelah migrasi tiket dan Catatan TS.`nBEGIN;`nSET LOCAL search_path TO helpdesk, pg_catalog;`n" + $ticketNotes + "`nCOMMIT;`n",[System.Text.UTF8Encoding]::new($false))
