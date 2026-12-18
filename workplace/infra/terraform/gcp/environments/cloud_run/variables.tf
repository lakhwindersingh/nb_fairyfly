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
