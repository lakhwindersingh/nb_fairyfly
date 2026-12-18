#!/usr/bin/env bash
set -euo pipefail

PROJECT_ID="${GCP_PROJECT_ID:-gen-lang-client-0876058616}"
REGION="${GCP_REGION:-us-central1}"

echo "🚀 Submitting Percipience Portal Cloud Build to project=${PROJECT_ID} region=${REGION}..."
gcloud builds submit . \
  --project="${PROJECT_ID}" \
  --config=cloudbuild.yaml \
  --substitutions="_REGION=${REGION}"

echo "✅ Deployment complete. Active Cloud Run URLs:"
gcloud run services list --project="${PROJECT_ID}" --region="${REGION}"
