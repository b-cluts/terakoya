#!/bin/sh
# Checks deploy/k3s/ without a cluster: puts the kustomization together and
# holds every object up against the Kubernetes schemas.
#
# It catches a misspelt field or a wrong type. It cannot tell whether the
# cluster will behave as the manifests hope; only a cluster can.
#
# The two tools run in containers (podman, or CONTAINER=docker), and the
# schemas are fetched from the network.
set -eu

CONTAINER="${CONTAINER:-podman}"
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

"$CONTAINER" run --rm -v "$root/deploy":/deploy:ro,Z registry.k8s.io/kustomize/kustomize:v5.4.3 \
    build /deploy/k3s > "$out/all.yaml"
"$CONTAINER" run --rm -v "$out":/out:ro,Z ghcr.io/yannh/kubeconform:v0.6.7 \
    -strict -summary -kubernetes-version 1.31.0 /out/all.yaml
