group.MapGet("/", (AppDbContext db) => db.Items.ToListAsync());
