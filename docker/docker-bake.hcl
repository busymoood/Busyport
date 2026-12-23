group "default" {
  targets = ["ide", "notes", "rust"]
}

target "common" {
  dockerfile = "docker/Dockerfile.common"
}

target "ide" {
  dockerfile = "docker/Dockerfile.ide"
  contexts = { common = "target:common" }
  tags = ["ghcr.io/busymoood/docker-ide:latest"]
}

target "notes" {
  dockerfile = "docker/Dockerfile.notes"
  contexts = { common = "target:common" }
  tags = ["ghcr.io/busymoood/docker-ide:notes"]
}

target "rust" {
  dockerfile = "docker/Dockerfile.rust"
  contexts = { ide = "target:ide" }
  tags = ["ghcr.io/busymoood/docker-ide:rust"]
}
