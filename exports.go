package main

import "C"

import (
	"context"
	"fmt"
	"sync"

	"github.com/lima-vm/lima/v2/pkg/instance"
	"github.com/lima-vm/lima/v2/pkg/limatmpl"
	"github.com/lima-vm/lima/v2/pkg/limatype"
)

const (
	limaErrFailedToCreateInstance C.int = -2
)

var instances struct {
	mu   sync.Mutex
	next C.int
	i    map[C.int]*limaInstance
}

type limaInstance struct {
	internal *limatype.Instance
}

func getInstance(i C.int) *limaInstance {
	instances.mu.Lock()
	defer instances.mu.Unlock()
	return instances.i[i]
}

//export LimaNew
func LimaNew() C.int {
	instances.mu.Lock()
	defer instances.mu.Unlock()

	if instances.i == nil {
		instances.i = map[C.int]*limaInstance{}
	}
	if instances.next == 0 {
		instances.next = 42<<16 + 1
	}
	id := instances.next
	instances.next++

	internal, err := createLimaInstance()
	if err != nil {
		return limaErrFailedToCreateInstance
	}

	i := &limaInstance{internal: internal}
	instances.i[id] = i
	return (C.int)(id)
}

//export LimaPrepare
func LimaPrepare(instance C.int) C.int {
	return 0
}

func createLimaInstance() (*limatype.Instance, error) {
	ctx := context.Background()
	tty := false
	tmpl := &limatmpl.Template{Name: "localstack"}

	instance, err := instance.Create(ctx, tmpl.Name, tmpl.Bytes, tty)
	if err != nil {
		return nil, fmt.Errorf("creating instance: %w", err)
	}

	return instance, nil
}

func main() {}
