# Keep generated files out of the build context

A Python image build sends a local virtual environment and test output to the builder because the Dockerfile copies the source tree. Inspect the image's normal build context, then add exclusions at that context root.

```dockerignore
.git
.venv
.pytest_cache
__pycache__
```

Keep the source, package metadata, and runtime resources used by `COPY` in the context. Build from the same working directory as CI. Check that the import path and application startup still work in a disposable image.
