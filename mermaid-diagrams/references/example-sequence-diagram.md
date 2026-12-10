# Submit a Sign-In Request

This sequence diagram shows a sign-in request and the response for valid or invalid credentials.

```mermaid
sequenceDiagram
    accTitle: Sign-In Request
    accDescr: The web app checks credentials with the identity service and shows the account page or an error.

    actor User
    participant App as Web app
    participant Auth as Identity service

    User->>App: Submit credentials
    App->>Auth: Validate credentials
    alt Credentials are valid
        Auth-->>App: Return access token
        App-->>User: Show account page
    else Credentials are invalid
        Auth-->>App: Return sign-in error
        App-->>User: Show error message
    end
```
