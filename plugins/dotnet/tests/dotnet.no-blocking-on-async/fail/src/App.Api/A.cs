var item = store.FindAsync(id, ct).Result;
store.SaveAsync(item).GetAwaiter().GetResult();
