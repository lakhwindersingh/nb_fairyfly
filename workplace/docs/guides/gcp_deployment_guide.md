# Percipience Portal — GCP Deployment Guide

Reference project configuration aligned with `nb_bugs`:
- **Project ID:** `gen-lang-client-0876058616`
- **Region / Zone:** `us-central1` / `us-central1-a`
- **Registry:** `gcr.io/gen-lang-client-0876058616/`

## 1. One-Command Cloud Build & Cloud Run Deploy
```bash
chmod +x workplace/infra/gcp/deploy.sh
./workplace/infra/gcp/deploy.sh
```
This builds and deploys two pure-Rust Cloud Run services:
1. `percipience-saas-portal` (`workplace/infra/docker/Dockerfile.saas`, `--mode saas`, port `8080`)
2. `percipience-control-center` (`workplace/infra/docker/Dockerfile.control-center`, `--mode control-center`, port `3100`)

## 2. Terraform Provisioning (Cloud Run v2 + Secret Manager + WORM GCS)
```bash
cd workplace/infra/terraform/gcp/environments/cloud_run
terraform init
terraform apply -var="portal_signing_secret=<strong-random-secret>"
```

## 3. Bind Local Nodes (`(a)`) to Deployed Control Center (`(b)`)
1. Copy the deployed `control_center_url` from `terraform output control_center_url` (or `gcloud run services describe percipience-control-center`).
2. In the SaaS Portal (`/onboarding`), create an enterprise account and mint a `.nblic` license using that `control_center_url`.
3. Import the `.nblic` into Control Center (`POST /api/control-center/license/import`) and upload it to each Local Workspace node (`POST /api/workspace/license/upload`).
