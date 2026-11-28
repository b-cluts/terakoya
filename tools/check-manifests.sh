#!/bin/sh
# Checks the manifests under deploy/ without a cluster: puts each kustomization together and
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

for which in k3s signin signin-stand-in; do
    echo "deploy/$which"
    "$CONTAINER" run --rm -v "$root/deploy":/deploy:ro,Z registry.k8s.io/kustomize/kustomize:v5.4.3 \
        build "/deploy/$which" > "$out/all.yaml"
    "$CONTAINER" run --rm -v "$out":/out:ro,Z ghcr.io/yannh/kubeconform:v0.6.7 \
        -strict -summary -kubernetes-version 1.31.0 /out/all.yaml
done
