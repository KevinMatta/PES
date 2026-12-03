var items = db.Items.FromSqlRaw($"select * from Items where Name = '{name}'");
