FROM mcr.microsoft.com/dotnet/sdk:10.0.404 AS build
FROM mcr.microsoft.com/dotnet/aspnet:10.0.15-noble-chiseled AS final
COPY --from=build /app/publish .
USER $APP_UID
HEALTHCHECK CMD ["dotnet", "App.dll", "--healthcheck"]
ENTRYPOINT ["dotnet", "App.dll"]
