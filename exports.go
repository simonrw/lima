package main

/*
#include <stdlib.h>
#include <stdint.h>

// Status constants matching limatype.Status
typedef enum {
    LIMA_STATUS_UNKNOWN = 0,
    LIMA_STATUS_UNINITIALIZED = 1,
    LIMA_STATUS_INSTALLING = 2,
    LIMA_STATUS_BROKEN = 3,
    LIMA_STATUS_STOPPED = 4,
    LIMA_STATUS_RUNNING = 5,
} LimaStatus;

// Error codes
typedef enum {
    LIMA_OK = 0,
    LIMA_ERR_INVALID_HANDLE = -1,
    LIMA_ERR_FAILED_TO_CREATE = -2,
    LIMA_ERR_NOT_FOUND = -3,
    LIMA_ERR_START_FAILED = -4,
    LIMA_ERR_STOP_FAILED = -5,
    LIMA_ERR_INVALID_NAME = -6,
    LIMA_ERR_INTERNAL = -99,
} LimaError;

// Instance info structure
typedef struct {
    char* name;
    char* status;
    int cpus;
    int64_t memory;
    int64_t disk;
    int ssh_local_port;
} LimaInstanceInfo;
*/
import "C"

import (
	"context"
	"os"
	"strings"
	"sync"
	"unsafe"

	"github.com/lima-vm/lima/v2/pkg/instance"
	"github.com/lima-vm/lima/v2/pkg/limatmpl"
	"github.com/lima-vm/lima/v2/pkg/limatype"
	"github.com/lima-vm/lima/v2/pkg/store"
	"github.com/lima-vm/lima/v2/pkg/templatestore"
)

// Handle type for instance references
type LimaHandle C.int

var instances struct {
	mu   sync.Mutex
	next C.int
	i    map[C.int]*limaInstance
	// Last error message for each handle (0 = global)
	lastError map[C.int]string
}

type limaInstance struct {
	internal *limatype.Instance
}

func getInstance(i C.int) *limaInstance {
	instances.mu.Lock()
	defer instances.mu.Unlock()
	return instances.i[i]
}

func initInstances() {
	if instances.i == nil {
		instances.i = make(map[C.int]*limaInstance)
	}
	if instances.lastError == nil {
		instances.lastError = make(map[C.int]string)
	}
	if instances.next == 0 {
		instances.next = 1
	}
}

func setError(handle C.int, err error) {
	instances.mu.Lock()
	defer instances.mu.Unlock()
	if instances.lastError == nil {
		instances.lastError = make(map[C.int]string)
	}
	if err != nil {
		instances.lastError[handle] = err.Error()
	} else {
		delete(instances.lastError, handle)
	}
}

func statusToEnum(status limatype.Status) C.LimaStatus {
	switch status {
	case limatype.StatusUninitialized:
		return C.LIMA_STATUS_UNINITIALIZED
	case limatype.StatusInstalling:
		return C.LIMA_STATUS_INSTALLING
	case limatype.StatusBroken:
		return C.LIMA_STATUS_BROKEN
	case limatype.StatusStopped:
		return C.LIMA_STATUS_STOPPED
	case limatype.StatusRunning:
		return C.LIMA_STATUS_RUNNING
	default:
		return C.LIMA_STATUS_UNKNOWN
	}
}

// LimaGetLastError returns the last error message for the given handle.
// Use handle 0 for global errors. Caller must free the returned string.
//
//export LimaGetLastError
func LimaGetLastError(handle C.int) *C.char {
	instances.mu.Lock()
	defer instances.mu.Unlock()
	if instances.lastError == nil {
		return nil
	}
	if msg, ok := instances.lastError[handle]; ok {
		return C.CString(msg)
	}
	return nil
}

// LimaNew creates a new lima instance with the given name and config bytes.
// Returns a handle on success, or a negative error code on failure.
//
//export LimaNew
func LimaNew(name *C.char, configBytes *C.char, configLen C.int) C.int {
	instances.mu.Lock()
	initInstances()
	id := instances.next
	instances.next++
	instances.mu.Unlock()

	ctx := context.Background()
	goName := C.GoString(name)
	goConfig := C.GoBytes(unsafe.Pointer(configBytes), configLen)

	inst, err := instance.Create(ctx, goName, goConfig, false)
	if err != nil {
		setError(0, err)
		return C.int(C.LIMA_ERR_FAILED_TO_CREATE)
	}

	instances.mu.Lock()
	instances.i[id] = &limaInstance{internal: inst}
	instances.mu.Unlock()

	return id
}

// LimaPrepare prepares an instance for starting.
// Returns LIMA_OK on success, or a negative error code on failure.
//
//export LimaPrepare
func LimaPrepare(handle C.int) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return C.int(C.LIMA_ERR_INVALID_HANDLE)
	}
	// Preparation is currently a no-op placeholder
	return C.int(C.LIMA_OK)
}

// LimaInspect looks up an existing instance by name.
// Returns a handle on success, or a negative error code on failure.
//
//export LimaInspect
func LimaInspect(name *C.char) C.int {
	instances.mu.Lock()
	initInstances()
	id := instances.next
	instances.next++
	instances.mu.Unlock()

	ctx := context.Background()
	goName := C.GoString(name)

	inst, err := store.Inspect(ctx, goName)
	if err != nil {
		setError(0, err)
		return C.int(C.LIMA_ERR_NOT_FOUND)
	}

	instances.mu.Lock()
	instances.i[id] = &limaInstance{internal: inst}
	instances.mu.Unlock()

	return id
}

// LimaStart starts the instance.
// Returns LIMA_OK on success, or a negative error code on failure.
//
//export LimaStart
func LimaStart(handle C.int) C.int {
	return LimaStartWithGuestAgent(handle, nil)
}

// LimaStartWithGuestAgent starts the instance with an optional custom guest agent path.
// If guestAgentPath is NULL, the default guest agent lookup is used.
// Returns LIMA_OK on success, or a negative error code on failure.
//
//export LimaStartWithGuestAgent
func LimaStartWithGuestAgent(handle C.int, guestAgentPath *C.char) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return C.int(C.LIMA_ERR_INVALID_HANDLE)
	}

	ctx := context.Background()

	var goGuestAgent string
	if guestAgentPath != nil {
		goGuestAgent = C.GoString(guestAgentPath)
	}

	err := instance.StartWithPaths(ctx, inst.internal, false, false, "", goGuestAgent)
	if err != nil {
		setError(handle, err)
		return C.int(C.LIMA_ERR_START_FAILED)
	}

	return C.int(C.LIMA_OK)
}

// LimaStop stops the instance.
// If force is non-zero, the instance is stopped forcibly.
// Returns LIMA_OK on success, or a negative error code on failure.
//
//export LimaStop
func LimaStop(handle C.int, force C.int) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return C.int(C.LIMA_ERR_INVALID_HANDLE)
	}

	ctx := context.Background()

	if force != 0 {
		instance.StopForcibly(inst.internal)
		return C.int(C.LIMA_OK)
	}

	err := instance.StopGracefully(ctx, inst.internal, false)
	if err != nil {
		setError(handle, err)
		return C.int(C.LIMA_ERR_STOP_FAILED)
	}

	return C.int(C.LIMA_OK)
}

// LimaGetStatus returns the status of the instance as an enum value.
//
//export LimaGetStatus
func LimaGetStatus(handle C.int) C.LimaStatus {
	inst := getInstance(handle)
	if inst == nil {
		return C.LIMA_STATUS_UNKNOWN
	}
	return statusToEnum(inst.internal.Status)
}

// LimaGetStatusString returns the status as a string.
// Caller must free the returned string.
//
//export LimaGetStatusString
func LimaGetStatusString(handle C.int) *C.char {
	inst := getInstance(handle)
	if inst == nil {
		return nil
	}
	return C.CString(string(inst.internal.Status))
}

// LimaGetName returns the name of the instance.
// Caller must free the returned string.
//
//export LimaGetName
func LimaGetName(handle C.int) *C.char {
	inst := getInstance(handle)
	if inst == nil {
		return nil
	}
	return C.CString(inst.internal.Name)
}

// LimaGetSSHPort returns the SSH local port for the instance.
// Returns 0 if the handle is invalid.
//
//export LimaGetSSHPort
func LimaGetSSHPort(handle C.int) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return 0
	}
	return C.int(inst.internal.SSHLocalPort)
}

// LimaGetInfo fills the provided info structure with instance details.
// Returns LIMA_OK on success, or a negative error code on failure.
// Caller must free the string fields in the info structure.
//
//export LimaGetInfo
func LimaGetInfo(handle C.int, info *C.LimaInstanceInfo) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return C.int(C.LIMA_ERR_INVALID_HANDLE)
	}

	info.name = C.CString(inst.internal.Name)
	info.status = C.CString(string(inst.internal.Status))
	info.cpus = C.int(inst.internal.CPUs)
	info.memory = C.int64_t(inst.internal.Memory)
	info.disk = C.int64_t(inst.internal.Disk)
	info.ssh_local_port = C.int(inst.internal.SSHLocalPort)

	return C.int(C.LIMA_OK)
}

// LimaFreeInfo frees the strings in an instance info structure.
//
//export LimaFreeInfo
func LimaFreeInfo(info *C.LimaInstanceInfo) {
	if info.name != nil {
		C.free(unsafe.Pointer(info.name))
		info.name = nil
	}
	if info.status != nil {
		C.free(unsafe.Pointer(info.status))
		info.status = nil
	}
}

// LimaList returns a null-terminated array of instance names.
// Caller must free the array and each string using LimaFreeList.
//
//export LimaList
func LimaList() **C.char {
	names, err := store.Instances()
	if err != nil {
		setError(0, err)
		return nil
	}

	// Allocate array of pointers (len + 1 for null terminator)
	size := C.size_t(len(names)+1) * C.size_t(unsafe.Sizeof((*C.char)(nil)))
	arr := (**C.char)(C.malloc(size))
	if arr == nil {
		return nil
	}

	// Convert to slice for easier indexing
	slice := unsafe.Slice(arr, len(names)+1)
	for i, name := range names {
		slice[i] = C.CString(name)
	}
	slice[len(names)] = nil // null terminator

	return arr
}

// LimaFreeList frees an array returned by LimaList.
//
//export LimaFreeList
func LimaFreeList(list **C.char) {
	if list == nil {
		return
	}
	// Free each string in the array
	for ptr := list; *ptr != nil; ptr = (**C.char)(unsafe.Pointer(uintptr(unsafe.Pointer(ptr)) + unsafe.Sizeof(*ptr))) {
		C.free(unsafe.Pointer(*ptr))
	}
	// Free the array itself
	C.free(unsafe.Pointer(list))
}

// LimaFree releases the handle and its associated resources.
//
//export LimaFree
func LimaFree(handle C.int) {
	instances.mu.Lock()
	defer instances.mu.Unlock()
	delete(instances.i, handle)
	delete(instances.lastError, handle)
}

// LimaFreeString frees a string returned by other Lima functions.
//
//export LimaFreeString
func LimaFreeString(s *C.char) {
	if s != nil {
		C.free(unsafe.Pointer(s))
	}
}

// LimaNewFromTemplate creates a new instance from a template name.
// If templateBasePath is non-NULL, it will be used as the template search path,
// overriding LIMA_TEMPLATES_PATH. This allows Rust bindings to pass the discovered
// template path directly, bypassing Go's environment variable caching issues.
// Returns a handle on success, or a negative error code on failure.
//
//export LimaNewFromTemplate
func LimaNewFromTemplate(templateName *C.char) C.int {
	return LimaNewFromTemplateWithPath(templateName, nil)
}

// LimaNewFromTemplateWithPath creates a new instance from a template name,
// using the specified template base path if provided.
// Returns a handle on success, or a negative error code on failure.
//
//export LimaNewFromTemplateWithPath
func LimaNewFromTemplateWithPath(templateName *C.char, templateBasePath *C.char) C.int {
	instances.mu.Lock()
	initInstances()
	id := instances.next
	instances.next++
	instances.mu.Unlock()

	ctx := context.Background()
	goTemplateName := C.GoString(templateName)

	// If a template base path was provided, temporarily set LIMA_TEMPLATES_PATH
	var origEnv string
	var hadEnv bool
	if templateBasePath != nil {
		goTemplatePath := C.GoString(templateBasePath)
		origEnv, hadEnv = os.LookupEnv("LIMA_TEMPLATES_PATH")
		os.Setenv("LIMA_TEMPLATES_PATH", goTemplatePath)
		defer func() {
			if hadEnv {
				os.Setenv("LIMA_TEMPLATES_PATH", origEnv)
			} else {
				os.Unsetenv("LIMA_TEMPLATES_PATH")
			}
		}()
	}

	// Normalize template name to ensure "template:" prefix
	locator := goTemplateName
	if !strings.HasPrefix(locator, "template:") {
		locator = "template:" + locator
	}

	// Load the template bytes
	tmpl, err := limatmpl.Read(ctx, "", locator)
	if err != nil {
		setError(0, err)
		return C.int(C.LIMA_ERR_FAILED_TO_CREATE)
	}

	// Embed all base templates and scripts (resolves inheritance)
	if err := tmpl.Embed(ctx, true, true); err != nil {
		setError(0, err)
		return C.int(C.LIMA_ERR_FAILED_TO_CREATE)
	}

	// Use template name from loaded template, fallback to input name
	instName := tmpl.Name
	if instName == "" {
		instName = goTemplateName
	}

	inst, err := instance.Create(ctx, instName, tmpl.Bytes, false)
	if err != nil {
		setError(0, err)
		return C.int(C.LIMA_ERR_FAILED_TO_CREATE)
	}

	instances.mu.Lock()
	instances.i[id] = &limaInstance{internal: inst}
	instances.mu.Unlock()

	return id
}

// LimaRefresh re-inspects the instance to update its status.
// Returns LIMA_OK on success, or a negative error code on failure.
//
//export LimaRefresh
func LimaRefresh(handle C.int) C.int {
	inst := getInstance(handle)
	if inst == nil {
		return C.int(C.LIMA_ERR_INVALID_HANDLE)
	}

	ctx := context.Background()
	updated, err := store.Inspect(ctx, inst.internal.Name)
	if err != nil {
		setError(handle, err)
		return C.int(C.LIMA_ERR_NOT_FOUND)
	}

	instances.mu.Lock()
	instances.i[handle].internal = updated
	instances.mu.Unlock()

	return C.int(C.LIMA_OK)
}

// LimaGetTemplatesPath returns the first valid template path that exists
// and contains templates, using Lima's template discovery logic.
// Returns NULL if no valid path is found.
// Caller must free the returned string.
//
//export LimaGetTemplatesPath
func LimaGetTemplatesPath() *C.char {
	// Use templatestore package to access template paths
	// This uses the same logic as the Lima CLI
	paths, err := templatestore.TemplatesPaths()
	if err != nil {
		return nil
	}

	// Find the first path that actually exists and contains files
	for _, path := range paths {
		if ents, readErr := os.ReadDir(path); readErr == nil && len(ents) > 0 {
			return C.CString(path)
		}
	}

	// When running as a C archive, usrlocal.ShareLima() can't find the executable,
	// so check standard installation paths manually as a fallback
	standardPaths := []string{
		"/opt/homebrew/share/lima/templates", // Homebrew on Apple Silicon
		"/usr/local/share/lima/templates",    // Homebrew on Intel Macs, standard Linux
		"/usr/share/lima/templates",          // Some Linux distributions
	}

	for _, path := range standardPaths {
		if ents, readErr := os.ReadDir(path); readErr == nil && len(ents) > 0 {
			return C.CString(path)
		}
	}

	// If no path exists with templates, return the first path from Lima's discovery
	// (will be created if user creates templates)
	if len(paths) > 0 {
		return C.CString(paths[0])
	}

	return nil
}

func main() {}
