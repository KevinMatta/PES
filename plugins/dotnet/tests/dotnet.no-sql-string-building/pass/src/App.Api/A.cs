var rows = db.Database.SqlQuery<int>($"select 1 where id = {id}");
var items = db.Items.FromSqlRaw("select * from Items where Id = {0}", id);
