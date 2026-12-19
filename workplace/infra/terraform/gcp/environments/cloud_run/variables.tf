variable "gcp_project_id" {
  description = "Google Cloud Project ID"
  type        = string
  default     = "gen-lang-client-0876058616"
}

variable "gcp_region" {
  description = "Google Cloud deployment region"
  type        = string
  default     = "us-central1"
}

variable "gcp_zone" {
  description = "Google Cloud compute zone"
  type        = string
  default     = "us-central1-a"
}

variable "saas_service_name" {
  description = "Cloud Run service name for (c) SaaS Internet Portal"
  type        = string
  default     = "percipience-saas-portal"
}

variable "control_center_service_name" {
  description = "Cloud Run service name for (b) Enterprise Control Center"
  type        = string
  default     = "percipience-control-center"
}

variable "control_center_ingress" {
  description = "Cloud Run ingress policy for Control Center (INGRESS_TRAFFIC_INTERNAL_ONLY or INGRESS_TRAFFIC_ALL)"
  type        = string
  default     = "INGRESS_TRAFFIC_ALL"
}

variable "portal_signing_secret" {
  description = "Signing secret for .nblic license minting and HMAC verification"
  type        = string
  sensitive   = true
}

variable "cloud_sql_instance" {
  description = "Existing Cloud SQL instance connection name"
  type        = string
  default     = "gen-lang-client-0876058616:us-central1:nb-market-replica"
}

variable "cloud_sql_instance_name" {
  description = "Short name of the existing Cloud SQL instance"
  type        = string
  default     = "nb-market-replica"
}

variable "app_db_name" {
  description = "Application-specific MySQL database schema"
  type        = string
  default     = "nb_percipience"
}

variable "app_db_user" {
  description = "Application MySQL database user"
  type        = string
  default     = "percipience"
}

variable "app_db_password" {
  description = "Password for application MySQL database user"
  type        = string
  sensitive   = true
  default     = "percipience"
}
