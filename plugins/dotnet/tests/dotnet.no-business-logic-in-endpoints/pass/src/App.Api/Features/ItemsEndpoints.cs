group.MapGet("/", (IItemStore store, CancellationToken ct) => store.ListAsync(ct));
