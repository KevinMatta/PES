package tests

import (
	"bytes"
	"go/format"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

const repoRoot = ".."

// goFiles returns every non-vendored .go file under dir (relative to the repository root).
func goFiles(t *testing.T, dir string) []string {
	t.Helper()
	var files []string
	root := filepath.Join(repoRoot, dir)
	err := filepath.WalkDir(root, func(path string, d fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if d.IsDir() && (d.Name() == ".git" || d.Name() == "vendor") {
			return filepath.SkipDir
		}
		if !d.IsDir() && strings.HasSuffix(path, ".go") {
			files = append(files, path)
		}
		return nil
	})
	if err != nil {
		t.Fatalf("walk %s: %v", dir, err)
	}
	return files
}

// modulePath reads the module path from go.mod.
func modulePath(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot, "go.mod"))
	if err != nil {
		t.Fatalf("read go.mod: %v", err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if rest, ok := strings.CutPrefix(strings.TrimSpace(line), "module "); ok {
			return strings.Trim(strings.TrimSpace(rest), `"`)
		}
	}
	t.Fatal("go.mod has no module directive")
	return ""
}

// importsOf lists the import paths of every Go file under dir (relative to the repository root).
func importsOf(t *testing.T, dir string) map[string][]string {
	t.Helper()
	result := make(map[string][]string)
	fset := token.NewFileSet()
	for _, path := range goFiles(t, dir) {
		file, err := parser.ParseFile(fset, path, nil, parser.ImportsOnly)
		if err != nil {
			t.Fatalf("parse %s: %v", path, err)
		}
		for _, spec := range file.Imports {
			imported, err := strconv.Unquote(spec.Path.Value)
			if err != nil {
				t.Fatalf("bad import in %s: %v", path, err)
			}
			result[path] = append(result[path], imported)
		}
	}
	return result
}

// assertNoImport fails when a file under dir imports the module package at or below forbidden.
func assertNoImport(t *testing.T, dir, forbidden string) {
	t.Helper()
	prefix := modulePath(t) + "/" + forbidden
	for path, imports := range importsOf(t, dir) {
		for _, imported := range imports {
			if imported == prefix || strings.HasPrefix(imported, prefix+"/") {
				t.Errorf("%s imports %s: %s must not depend on %s", path, imported, dir, forbidden)
			}
		}
	}
}

func TestSourceIsGofmtFormatted(t *testing.T) {
	for _, path := range goFiles(t, ".") {
		src, err := os.ReadFile(path)
		if err != nil {
			t.Fatalf("read %s: %v", path, err)
		}
		formatted, err := format.Source(src)
		if err != nil {
			t.Errorf("%s does not parse: %v", path, err)
			continue
		}
		if !bytes.Equal(src, formatted) {
			t.Errorf("%s is not gofmt-formatted: run `gofmt -w .`", path)
		}
	}
}
