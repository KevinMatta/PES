builder.Services.AddCors(options => options.AddDefaultPolicy(p => p.WithOrigins(origins)));
app.UseCors();
