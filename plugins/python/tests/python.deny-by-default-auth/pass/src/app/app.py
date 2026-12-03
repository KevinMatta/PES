app.include_router(router, dependencies=[Depends(require_auth)])
