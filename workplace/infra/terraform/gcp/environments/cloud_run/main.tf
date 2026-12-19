# ==============================================================================
# Percipience Portal — GCP Cloud Run Deployment Infrastructure
# Reference Project: gen-lang-client-0876058616 (us-central1)
# ==============================================================================

terraform {
  required_version = ">= 1.9.0"
  required_providers {
    google = {
      source  = "hashicorp/google"
      version = "~> 5.30.0"
    }
  }
}

provider "google" {
  project = var.gcp_project_id
  region  = var.gcp_region
  zone    = var.gcp_zone
}

# ------------------------------------------------------------------------------
# 0. Application Database & User on Existing Cloud SQL MySQL Instance
# ------------------------------------------------------------------------------
resource "google_sql_database" "percipience_db" {
  name     = var.app_db_name
  instance = var.cloud_sql_instance_name
}

resource "google_sql_user" "percipience_user" {
  name     = var.app_db_user
  instance = var.cloud_sql_instance_name
  password = var.app_db_password
}

# ------------------------------------------------------------------------------
# 1. Secret Manager (HMAC / Ed25519 Portal Signing Secret)
# ------------------------------------------------------------------------------
resource "google_secret_manager_secret" "portal_secret" {
  secret_id = "percipience-portal-secret"
  replication {
    auto {}
  }
}

resource "google_secret_manager_secret_version" "portal_secret_val" {
  secret      = google_secret_manager_secret.portal_secret.id
  secret_data = var.portal_signing_secret
}

# ------------------------------------------------------------------------------
# 2. Immutable Cloud Storage Bucket (Merkle Audit Receipts & .nblic Archive)
# ------------------------------------------------------------------------------
resource "google_storage_bucket" "merkle_audit" {
  name                        = "${var.gcp_project_id}-percipience-merkle-audit"
  location                    = var.gcp_region
  uniform_bucket_level_access = true
  force_destroy               = false

  retention_policy {
    retention_period = 2592000 # 30 days WORM retention
  }
}

# ------------------------------------------------------------------------------
# 3. Cloud Run v2: (c) SaaS Internet-Facing Portal
# ------------------------------------------------------------------------------
resource "google_cloud_run_v2_service" "saas_portal" {
  name     = var.saas_service_name
  location = var.gcp_region
  ingress  = "INGRESS_TRAFFIC_ALL"

  template {
    scaling {
      min_instance_count = 1
    }
    containers {
      image = "gcr.io/${var.gcp_project_id}/${var.saas_service_name}:latest"
      ports {
        container_port = 8080
      }
      env {
        name  = "PERCIPIENCE_PORTAL_MODE"
        value = "saas"
      }
      env {
        name  = "GCP_PROJECT_ID"
        value = var.gcp_project_id
      }
      env {
        name = "PERCIPIENCE_PORTAL_SECRET"
        value_source {
          secret_key_ref {
            secret  = google_secret_manager_secret.portal_secret.secret_id
            version = "latest"
          }
        }
      }
      resources {
        limits = {
          cpu    = "1"
          memory = "512Mi"
        }
      }
    }
  }
}

resource "google_cloud_run_v2_service_iam_member" "saas_public" {
  project  = var.gcp_project_id
  location = var.gcp_region
  name     = google_cloud_run_v2_service.saas_portal.name
  role     = "roles/run.invoker"
  member   = "allUsers"
}

# ------------------------------------------------------------------------------
# 4. Persistent Multi-Tenant State Bucket for Backup Cloud Control Center
# ------------------------------------------------------------------------------
resource "google_storage_bucket" "control_center_state" {
  name                        = "${var.gcp_project_id}-percipience-cc-state"
  location                    = var.gcp_region
  uniform_bucket_level_access = true
  force_destroy               = false
}

# ------------------------------------------------------------------------------
# 5. Cloud Run v2: (b) Enterprise Control Center (Backup Multi-Tenant Host)
# ------------------------------------------------------------------------------
resource "google_cloud_run_v2_service" "control_center" {
  name     = var.control_center_service_name
  location = var.gcp_region
  ingress  = var.control_center_ingress

  template {
    scaling {
      min_instance_count = 1
    }
    volumes {
      name = "cc-state"
      gcs {
        bucket    = google_storage_bucket.control_center_state.name
        read_only = false
      }
    }
    volumes {
      name = "cloudsql"
      cloud_sql_instance {
        instances = [var.cloud_sql_instance]
      }
    }
    containers {
      image = "gcr.io/${var.gcp_project_id}/${var.control_center_service_name}:latest"
      ports {
        container_port = 3100
      }
      volume_mounts {
        name       = "cc-state"
        mount_path = "/data"
      }
      volume_mounts {
        name       = "cloudsql"
        mount_path = "/cloudsql"
      }
      env {
        name  = "PERCIPIENCE_PORTAL_MODE"
        value = "control-center"
      }
      env {
        name  = "DATABASE_URL"
        value = "mysql://${var.app_db_user}:${var.app_db_password}@localhost/${var.app_db_name}?unix_socket=/cloudsql/${var.cloud_sql_instance}"
      }
      env {
        name  = "PERCIPIENCE_DATA_DIR"
        value = "/data"
      }
      env {
        name  = "PERCIPIENCE_AUTH_MODE"
        value = "strict"
      }
      env {
        name  = "GCP_PROJECT_ID"
        value = var.gcp_project_id
      }
      env {
        name = "PERCIPIENCE_PORTAL_SECRET"
        value_source {
          secret_key_ref {
            secret  = google_secret_manager_secret.portal_secret.secret_id
            version = "latest"
          }
        }
      }
      env {
        name = "PERCIPIENCE_AUTH_SECRET"
        value_source {
          secret_key_ref {
            secret  = google_secret_manager_secret.portal_secret.secret_id
            version = "latest"
          }
        }
      }
      resources {
        limits = {
          cpu    = "2"
          memory = "1Gi"
        }
      }
    }
  }
}
