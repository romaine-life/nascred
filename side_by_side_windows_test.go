package nascred

// Compares the Rust crate's reads of this logon (rust/examples/side_by_side.rs) with the
// Go's: Exists (whether a NelsonNAS credential is held) and Desktop (a desktop session).
// Both only read; Write is not run, since it would replace this logon's credential. It
// runs only when NASCRED_SIDE_BY_SIDE names the built driver:
//
//	cargo build --manifest-path rust/Cargo.toml --example side_by_side
//	NASCRED_SIDE_BY_SIDE=target/debug/examples/side_by_side.exe go test -run TestSideBySide -v .

import (
	"fmt"
	"os"
	"os/exec"
	"strings"
	"testing"
)

func TestSideBySide(t *testing.T) {
	driver := os.Getenv("NASCRED_SIDE_BY_SIDE")
	if driver == "" {
		t.Skip("NASCRED_SIDE_BY_SIDE does not name the Rust driver")
	}
	out, err := exec.Command(driver).Output()
	if err != nil {
		t.Fatal(err)
	}
	rust := strings.TrimSpace(string(out))
	goSide := fmt.Sprintf("exists=%t desktop=%t", Exists(), Desktop())
	if rust != goSide {
		t.Fatalf("Go %q, Rust %q", goSide, rust)
	}
	t.Logf("same: %s", goSide)
}
