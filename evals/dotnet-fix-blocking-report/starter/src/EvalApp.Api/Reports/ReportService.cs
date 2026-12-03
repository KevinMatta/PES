namespace EvalApp.Api.Reports;

internal sealed class ReportService(HttpClient http)
{
    public string Generate(Uri source)
    {
        Console.WriteLine("generating report");
        var body = http.GetStringAsync(source).Result;
        return body.ToUpperInvariant();
    }
}
