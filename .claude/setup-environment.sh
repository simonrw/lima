#!/bin/bash
# Setup script for Lima development environment
# Downloads and installs Lima from pre-built binaries (no local build required)

set -euo pipefail

# This script is intended only for the Claude Code cloud environment
if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
    echo "Error: This setup script is intended for the Claude Code cloud environment only."
    echo "Set CLAUDE_CODE_REMOTE=true to override this check."
    exit 1
fi

# Handle root execution - install wrappers as root, then re-execute as claude user
TARGET_USER="claude"
if [ "$(id -u)" = "0" ]; then
    if ! id "$TARGET_USER" &>/dev/null; then
        echo "Error: Cannot run as root and $TARGET_USER user does not exist."
        exit 1
    fi

    # Install wrapper scripts as root (needs write access to /usr/local/bin)
    install_root_wrappers() {
        local wrapper_dir="/usr/local/bin"
        local lima_bin_dir="/home/$TARGET_USER/.local/bin"

        echo "Installing wrapper scripts to $wrapper_dir..."

        # List of lima binaries to wrap
        local binaries=("limactl" "lima" "apptainer" "docker" "kubectl" "nerdctl" "podman")

        for bin in "${binaries[@]}"; do
            local real_bin="$lima_bin_dir/$bin"
            local wrapper="$wrapper_dir/$bin"

            # Create wrapper that will delegate to the real binary as claude user
            cat > "$wrapper" << 'WRAPPER_START'
#!/bin/bash
# Wrapper to run BINARY as USER (lima cannot run as root)
WRAPPER_START
            cat >> "$wrapper" << WRAPPER_END
REAL_BIN="$real_bin"
TARGET_USER="$TARGET_USER"
WRAPPER_END
            cat >> "$wrapper" << 'WRAPPER_BODY'
if [ "$(id -u)" = "0" ]; then
    # Use printf %q to properly escape arguments for su -c
    exec su -s /bin/bash "$TARGET_USER" -c "$REAL_BIN $(printf '%q ' "$@")"
else
    exec "$REAL_BIN" "$@"
fi
WRAPPER_BODY
            chmod +x "$wrapper"
            echo "  Created wrapper: $bin"
        done
    }

    install_root_wrappers

    echo "Re-executing as $TARGET_USER user to install Lima..."
    exec su -s /bin/bash "$TARGET_USER" -c "CLAUDE_CODE_REMOTE='$CLAUDE_CODE_REMOTE' '$0' $*"
fi

# Configuration
INSTALL_DIR="${LIMA_INSTALL_DIR:-$HOME/.local}"
LIMA_REPO="lima-vm/lima"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check for required tools
check_dependencies() {
    local missing=()

    for cmd in curl tar; do
        if ! command -v "$cmd" &> /dev/null; then
            missing+=("$cmd")
        fi
    done

    if [ ${#missing[@]} -ne 0 ]; then
        log_error "Missing required tools: ${missing[*]}"
        exit 1
    fi

    # jq is optional - we can use grep as fallback
    if ! command -v jq &> /dev/null; then
        log_warn "jq not found, using fallback method to get latest version"
    fi
}

# Get the latest Lima version from GitHub
get_latest_version() {
    local version
    if command -v jq &> /dev/null; then
        version=$(curl -fsSL "https://api.github.com/repos/${LIMA_REPO}/releases/latest" | jq -r .tag_name)
    else
        # Fallback without jq
        version=$(curl -fsSL "https://api.github.com/repos/${LIMA_REPO}/releases/latest" | grep -oP '"tag_name":\s*"\K[^"]+')
    fi
    echo "$version"
}

# Detect system architecture
get_arch() {
    local arch
    arch=$(uname -m)
    # Lima uses x86_64 and aarch64 naming
    case "$arch" in
        x86_64|amd64)
            echo "x86_64"
            ;;
        aarch64|arm64)
            echo "aarch64"
            ;;
        *)
            log_error "Unsupported architecture: $arch"
            exit 1
            ;;
    esac
}

# Detect operating system
get_os() {
    local os
    os=$(uname -s)
    case "$os" in
        Linux|Darwin)
            echo "$os"
            ;;
        *)
            log_error "Unsupported operating system: $os"
            exit 1
            ;;
    esac
}

# Download and install Lima
install_lima() {
    local version="$1"
    local os="$2"
    local arch="$3"

    # Strip 'v' prefix for filename (e.g., v1.0.0 -> 1.0.0)
    local version_num="${version#v}"

    local base_url="https://github.com/${LIMA_REPO}/releases/download/${version}"
    local main_archive="lima-${version_num}-${os}-${arch}.tar.gz"
    local guest_archive="lima-additional-guestagents-${version_num}-${os}-${arch}.tar.gz"

    # Create install directory
    mkdir -p "$INSTALL_DIR"

    log_info "Downloading Lima ${version} for ${os}-${arch}..."

    # Download and extract main Lima binaries
    local main_url="${base_url}/${main_archive}"
    log_info "Fetching: ${main_url}"
    if ! curl -fsSL "$main_url" | tar -xzf - -C "$INSTALL_DIR"; then
        log_error "Failed to download main Lima archive"
        log_error "URL: $main_url"
        exit 1
    fi

    # Download additional guest agents (Lima v1.1+)
    log_info "Downloading additional guest agents..."
    local guest_url="${base_url}/${guest_archive}"
    if curl -fsSL "$guest_url" | tar -xzf - -C "$INSTALL_DIR" 2>/dev/null; then
        log_info "Additional guest agents installed"
    else
        log_warn "Additional guest agents not available (this is normal for Lima < v1.1)"
    fi

    log_info "Lima installed to: $INSTALL_DIR"
}

# Update PATH if needed
setup_path() {
    local bin_dir="$INSTALL_DIR/bin"

    if [[ ":$PATH:" != *":$bin_dir:"* ]]; then
        log_warn "Lima bin directory is not in PATH"
        log_info "Add the following to your shell profile (~/.bashrc or ~/.zshrc):"
        echo ""
        echo "  export PATH=\"$bin_dir:\$PATH\""
        echo ""

        # Also export for current session
        export PATH="$bin_dir:$PATH"
        log_info "PATH updated for current session"
    fi
}

# Verify installation
verify_installation() {
    local bin_dir="$INSTALL_DIR/bin"

    if [ -x "$bin_dir/limactl" ]; then
        log_info "Installation verified successfully!"
        log_info "Lima version: $("$bin_dir/limactl" --version 2>/dev/null || echo "unknown")"
        return 0
    else
        log_error "Installation verification failed - limactl not found"
        return 1
    fi
}

# Main
main() {
    echo "================================"
    echo "  Lima Environment Setup Script"
    echo "================================"
    echo ""

    log_info "Checking dependencies..."
    check_dependencies

    log_info "Detecting system..."
    local os arch version
    os=$(get_os)
    arch=$(get_arch)
    log_info "Detected: ${os}-${arch}"

    log_info "Fetching latest Lima version..."
    version=$(get_latest_version)
    log_info "Latest version: ${version}"

    install_lima "$version" "$os" "$arch"

    setup_path

    echo ""
    verify_installation

    echo ""
    log_info "Setup complete!"
    log_info "Run 'limactl start' to create your first VM"
}

main "$@"
