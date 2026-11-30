// Package nascred signs a logon in to the NAS: it writes the NelsonNAS credential for that
// logon only, from OpenBao's nas/automation, and proves it with a read. home-sync signs in
// each half of a desktop logon with it, and log-ship, a task with a logon of its own when it
// runs with the PC's password, signs in that logon (AHT-181). See home-sync's docs, NAS
// sign-in. It is public because home-sync is in its own repository
// (romaine-life/home-sync, AHT-231).
package nascred

import (
	"context"
	"fmt"
	"strings"
	"time"
	"unsafe"

	nas "forgejo.romaine.life/romaine-life/nas-admin"
	"golang.org/x/sys/windows"
)

// Retry is the wait between tries: a session that just failed keeps failing for up to
// about a minute after the credential is saved (HOMECFG-85).
const Retry = 10 * time.Second

// SignIn is one logon's sign-in, with what it reads and writes passed in.
type SignIn struct {
	// Desktop says the logon has a desktop, so it can hold a credential and a read
	// counts only with one behind it.
	Desktop bool
	// What is read to prove the sign-in, named in the error when it never reads.
	Name     string
	Exists   func() bool
	Read     func() error
	Password func() (string, error)
	Write    func(password string) error
	Now      func() time.Time
	Sleep    func(time.Duration)
}

// SignedIn says whether the logon already reads the NAS. A live connection reads fine
// with no credential behind it and fails at its next reconnect, so a logon with a desktop
// needs both; a logon with none (SSH, or a task's own logon) needs only the read.
func (s SignIn) SignedIn() bool { return (!s.Desktop || s.Exists()) && s.Read() == nil }

// Run writes the credential, retrying OpenBao until the deadline, and returns nil only
// once the read passes.
func (s SignIn) Run(deadline time.Time) error {
	for {
		password, err := s.Password()
		if err == nil {
			if err := s.Write(password); err != nil {
				return err
			}
			return s.Await(deadline)
		}
		if Final(err) || s.Now().After(deadline) {
			return err
		}
		s.Sleep(Retry)
	}
}

// Await retries the read until the deadline.
func (s SignIn) Await(deadline time.Time) error {
	for {
		err := s.Read()
		if err == nil {
			return nil
		}
		if !s.Now().Before(deadline) {
			return fmt.Errorf("can't read %s: %w", s.Name, err)
		}
		s.Sleep(Retry)
	}
}

// Final says an OpenBao error won't pass with time: this PC isn't, or is no longer,
// registered.
func Final(err error) bool {
	m := err.Error()
	return strings.Contains(m, "isn't registered") || strings.Contains(m, "device_revoked") || strings.Contains(m, "device_not_registered")
}

// Password reads the NAS password from OpenBao with this PC's device key: the nas
// package's read, the one place it is.
func Password(ctx context.Context) (string, error) { return nas.PasswordContext(ctx) }

type credential struct {
	Flags, Type             uint32
	Target, Comment         *uint16
	LastWritten             windows.Filetime
	BlobSize                uint32
	Blob                    *byte
	Persist, AttributeCount uint32
	Attributes              uintptr
	TargetAlias, UserName   *uint16
}

// Exists says whether this logon holds a NelsonNAS credential. CredRead can't answer
// this: unelevated, it returned the elevated half's credential while SMB and
// CredEnumerate both found none (HOMECFG-177).
func Exists() bool {
	var count uint32
	var list uintptr
	dll := windows.NewLazySystemDLL("advapi32.dll")
	r, _, _ := dll.NewProc("CredEnumerateW").Call(uintptr(unsafe.Pointer(windows.StringToUTF16Ptr("NelsonNAS"))), 0, uintptr(unsafe.Pointer(&count)), uintptr(unsafe.Pointer(&list)))
	if r == 0 {
		return false
	}
	dll.NewProc("CredFree").Call(list)
	return count > 0
}

// Write saves the credential for this logon only (CRED_PERSIST_SESSION), which also
// replaces a saved one of the same name.
func Write(password string) error {
	blob := windows.StringToUTF16(password)
	defer clear(blob)
	c := credential{Type: 2, Target: windows.StringToUTF16Ptr("NelsonNAS"), UserName: windows.StringToUTF16Ptr("automation"), Persist: 1, BlobSize: uint32((len(blob) - 1) * 2), Blob: (*byte)(unsafe.Pointer(&blob[0]))}
	r, _, err := windows.NewLazySystemDLL("advapi32.dll").NewProc("CredWriteW").Call(uintptr(unsafe.Pointer(&c)), 0)
	if r == 0 {
		return fmt.Errorf("saving logon-only NAS credential: %w", err)
	}
	return nil
}

// Desktop says whether this process runs in a desktop session. A task that runs with
// the PC's password runs in session 0, with none, signed in or not.
func Desktop() bool {
	var session uint32
	if err := windows.ProcessIdToSessionId(windows.GetCurrentProcessId(), &session); err != nil {
		return false
	}
	return session != 0
}
