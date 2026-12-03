try {
  run();
} catch (error) {
  report(error);
}
try {
  run();
} catch {
  // intentionally ignored: best effort
}
