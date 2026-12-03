package nascred

// Records the Go's sign-in over generated cases into compare/cases.jsonl, for the Rust
// crate's test (rust/src/compare.rs) to replay: SignIn's Run and SignedIn with stand-in
// reads, writes, OpenBao answers and a stand-in clock, every call each makes in order,
// and Final over OpenBao's errors. It runs only when NASCRED_RECORD is set:
//
//	NASCRED_RECORD=1 go test -run TestRecordForRust .

import (
	"encoding/json"
	"errors"
	"math/rand/v2"
	"os"
	"testing"
	"time"
)

// recCase is one case: its stand-ins' answers in turn, the calls made and the answer.
type recCase struct {
	Op        string   `json:"op"`
	Desktop   bool     `json:"desktop,omitempty"`
	Exists    bool     `json:"exists,omitempty"`
	Name      string   `json:"name,omitempty"`
	Passwords []string `json:"passwords,omitempty"` // "ok:<pw>" or an error
	Writes    []string `json:"writes,omitempty"`    // "" or an error
	Reads     []string `json:"reads,omitempty"`     // "" or an error
	Deadline  int64    `json:"deadline,omitempty"`  // seconds from the start
	Err       string   `json:"err,omitempty"`       // final: the error
	Calls     []string `json:"calls"`
	Out       string   `json:"out"`
}

var recErrors = []string{
	"cannot reach OpenBao: dial tcp: i/o timeout", "this PC isn't registered", "device_revoked",
	"OpenBao: 403 device_not_registered", "permission denied", "Device_Revoked", "", "context deadline exceeded",
}

func TestRecordForRust(t *testing.T) {
	if os.Getenv("NASCRED_RECORD") == "" {
		t.Skip("NASCRED_RECORD is not set")
	}
	rng := rand.New(rand.NewPCG(83, 52))
	pick := func(list []string) string { return list[rng.IntN(len(list))] }
	var cases []recCase
	for i := range 4000 {
		c := recCase{Op: []string{"run", "signed_in"}[i%2], Desktop: rng.IntN(2) == 0, Exists: rng.IntN(2) == 0,
			Name:     pick([]string{`\\NelsonNAS\files`, "the NAS", ""}),
			Deadline: []int64{-10, 0, 5, 10, 20, 30, 60, 95}[rng.IntN(8)]}
		for range rng.IntN(5) + 1 {
			if rng.IntN(3) == 0 {
				c.Passwords = append(c.Passwords, "ok:"+pick([]string{"pw", "p ä 👍", ""}))
			} else {
				c.Passwords = append(c.Passwords, pick(recErrors[:6]))
			}
		}
		for range rng.IntN(3) + 1 {
			c.Writes = append(c.Writes, pick([]string{"", "", "", "saving logon-only NAS credential: Access is denied."}))
		}
		for range rng.IntN(12) + 1 {
			c.Reads = append(c.Reads, pick([]string{"", "", "open \\\\NelsonNAS\\files: The network path was not found.", "logon failure"}))
		}
		next := func(list []string, n *int) string {
			v := list[min(*n, len(list)-1)]
			*n++
			return v
		}
		var np, nw, nr int
		start := time.Unix(1_000_000_000, 0)
		elapsed := time.Duration(0)
		var calls []string
		s := SignIn{
			Desktop: c.Desktop, Name: c.Name,
			Exists: func() bool { calls = append(calls, "exists"); return c.Exists },
			Read: func() error {
				calls = append(calls, "read")
				if e := next(c.Reads, &nr); e != "" {
					return errors.New(e)
				}
				return nil
			},
			Password: func() (string, error) {
				calls = append(calls, "password")
				v := next(c.Passwords, &np)
				if len(v) >= 3 && v[:3] == "ok:" {
					return v[3:], nil
				}
				return "", errors.New(v)
			},
			Write: func(pw string) error {
				calls = append(calls, "write:"+pw)
				if e := next(c.Writes, &nw); e != "" {
					return errors.New(e)
				}
				return nil
			},
			Now:   func() time.Time { calls = append(calls, "now"); return start.Add(elapsed) },
			Sleep: func(d time.Duration) { calls = append(calls, "sleep:"+d.String()); elapsed += d },
		}
		switch c.Op {
		case "run":
			c.Out = errText(s.Run(start.Add(time.Duration(c.Deadline) * time.Second)))
		case "signed_in":
			c.Out = map[bool]string{true: "true", false: "false"}[s.SignedIn()]
		}
		c.Calls = calls
		cases = append(cases, c)
	}
	for range 500 {
		e := pick(recErrors) + pick(recErrors)
		cases = append(cases, recCase{Op: "final", Err: e, Calls: []string{},
			Out: map[bool]string{true: "true", false: "false"}[Final(errors.New(e))]})
	}
	f, err := os.Create("compare/cases.jsonl")
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	enc := json.NewEncoder(f)
	for _, c := range cases {
		if err := enc.Encode(c); err != nil {
			t.Fatal(err)
		}
	}
	t.Logf("%d cases", len(cases))
}

func errText(err error) string {
	if err == nil {
		return "ok"
	}
	return "error: " + err.Error()
}
