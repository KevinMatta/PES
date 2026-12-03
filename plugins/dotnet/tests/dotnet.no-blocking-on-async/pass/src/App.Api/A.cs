var item = await store.FindAsync(id, ct);
return TypedResults.Ok(item);
