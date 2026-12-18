output "gcp_project_id" {
  value = var.gcp_project_id
}

output "gcp_region" {
  value = var.gcp_region
}

output "saas_portal_url" {
  description = "Public URL of (c) SaaS Portal on Cloud Run"
  value       = google_cloud_run_v2_service.saas_portal.uri
}

output "control_center_url" {
  description = "URL of (b) Enterprise Control Center on Cloud Run"
  value       = google_cloud_run_v2_service.control_center.uri
}

output "merkle_audit_bucket" {
  description = "Immutable GCS bucket for Merkle receipts"
  value       = google_storage_bucket.merkle_audit.name
}
