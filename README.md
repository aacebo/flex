# MS CLI

The Agent ID model introduces two additional paths: **agent identity-based agents (AAI)** and **Agentic User-based agents (AUI)**.

I've traced these against both Microsoft Graph documentation and the [A365 CLI source code](https://github.com/microsoft/Agent365-devTools?utm_source=chatgpt.com).

## **1. Unified registration lifecycle**

```mermaid
flowchart TD
    A["Authenticate"] --> B{"Registration type"}

    B -->|Traditional bot| C["Entra application"]
    C --> D{"Hosting type"}
    D --> E["Teams-managed bot"]
    D --> F["Azure-managed bot"]
    E --> G["Teams app manifest"]
    F --> G
    G --> H["Teams catalog / Store"]

    B -->|Agent ID| I["Agent identity blueprint"]
    I --> J["Blueprint principal"]
    J --> K["Credentials"]
    K --> L["Permissions and inheritance"]
    L --> M{"Agent type"}

    M -->|AAI| N["Agent identity"]
    N --> O["Agent 365 registration"]
    O --> P["Register messaging endpoint"]

    M -->|AUI| Q["Register messaging endpoint"]
    Q --> R["Agent template manifest"]
    R --> S["M365 admin center publication"]
    S --> T["Provision AI teammate"]
    T --> U["Agent identity + Agentic User"]
    U --> V["Teams onboarding"]
```

## **2. Shared Agent ID provisioning**

All endpoints in this section use Microsoft Graph.

| # | Operation                                     | API                                                                                          |
| - | --------------------------------------------- | -------------------------------------------------------------------------------------------- |
| 1 | Create blueprint                              | `POST /v1.0/applications/microsoft.graph.agentIdentityBlueprint`                             |
| 2 | Create blueprint principal                    | `POST /v1.0/servicePrincipals/microsoft.graph.agentIdentityBlueprintPrincipal`               |
| 3 | Configure blueprint                           | `PATCH /v1.0/applications/{id}`                                                              |
| 4 | Generate client secret                        | `POST /v1.0/applications/{id}/addPassword`                                                   |
| 5 | Configure federated credentials (alternative) | `POST /v1.0/applications/{id}/federatedIdentityCredentials`                                  |
| 6 | Configure permission inheritance              | `POST /v1.0/applications/{id}/microsoft.graph.agentIdentityBlueprint/inheritablePermissions` |
| 7 | Grant delegated permissions                   | `POST /v1.0/oauth2PermissionGrants`                                                          |
| 8 | Grant application permissions                 | `POST /v1.0/servicePrincipals/{id}/appRoleAssignments`                                       |

Blueprint configuration also includes:

- Sponsors and owners.
- `managerApplications` for platform manageability.
- Application identifier URI.
- Exposed OAuth scopes.
- Permissions for Messaging Bot API, Graph and other required resources.

These identity operations have documented Graph v1.0 endpoints, although A365 still uses certain beta equivalents.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://learn.microsoft.com\&sz=32)

Microsoft Learn+3



## **3. AAI — agent identity-based agent**

This is the non-user-backed registration path commonly used for a standalone agent.

| #  | Operation                                | Service            | API                                                          |
| -- | ---------------------------------------- | ------------------ | ------------------------------------------------------------ |
| 9  | Authenticate as blueprint                | Entra ID           | `POST /{tenant}/oauth2/v2.0/token`                           |
| 10 | Create agent identity                    | Graph              | `POST /v1.0/servicePrincipals/microsoft.graph.agentIdentity` |
| 11 | Grant additional application permissions | Graph              | `POST /v1.0/servicePrincipals/{id}/appRoleAssignments`       |
| 12 | Register agent in A365                   | Graph              | `POST /beta/copilot/agentRegistrations`                      |
| 13 | Configure messaging endpoint             | A365 / Teams Graph | `POST /agents/botManagement/createAgentBlueprint`            |

Corresponding command:

```
a365 setup all --m365
```

The registry entry is separate from the Entra identity itself. The registration API is used by the current [A365 Graph client](https://github.com/microsoft/Agent365-devTools/blob/acaa86431a138a0ea556749dc4fa0899915b052c/src/Microsoft.Agents.A365.DevTools.Cli/Services/GraphApiService.cs?utm_source=chatgpt.com).

## **4. AUI — Agentic User-based agent**

After shared blueprint provisioning:

| #  | Operation                    | Service            | API                                                          |
| -- | ---------------------------- | ------------------ | ------------------------------------------------------------ |
| 9  | Configure messaging endpoint | A365 / Teams Graph | `POST /agents/botManagement/createAgentBlueprint`            |
| 10 | Generate agent template ZIP  | Local              | `a365 publish`                                               |
| 11 | Upload package               | M365 admin center  | Portal workflow                                              |
| 12 | Activate package             | Graph (beta)       | `POST /beta/copilot/admin/catalog/packages/{id}/publish`     |
| 13 | Provision AI teammate        | Graph (beta)       | `POST /beta/aiTeammateManagement/aiTeammates`                |
| 14 | Poll provisioning status     | Graph (beta)       | `GET /beta/aiTeammateManagement/lifecycleOperations('{id}')` |
| 15 | Wait for Teams onboarding    | Messaging endpoint | Lifecycle notification                                       |

The AI teammate provisioning API coordinates creation of the agent identity and Agentic User. It is asynchronous and tenant availability must be verified.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://learn.microsoft.com\&sz=32)

Microsoft Learn+1



### **Lower-level Agentic User operations**

For managing the underlying directory resources:

| Operation         | Graph API                                                    |
| ----------------- | ------------------------------------------------------------ |
| Create identity   | `POST /v1.0/servicePrincipals/microsoft.graph.agentIdentity` |
| Create agent user | `POST /v1.0/users/microsoft.graph.agentUser`                 |
| Assign manager    | `PUT /v1.0/users/{id}/manager/$ref`                          |
| Assign license    | `POST /v1.0/users/{id}/assignLicense`                        |
| Add to team       | `POST /v1.0/teams/{id}/members`                              |
| Add to chat       | `POST /v1.0/chats/{id}/members`                              |

Creating these directory objects individually is not necessarily equivalent to completing the full Teams AI teammate onboarding workflow.

## **5. Messaging endpoint registration**

This is particularly important: the newer A365 implementation no longer requires an Azure Bot Service registration for this path.

```
POST https://agent365.svc.cloud.microsoft/agents/botManagement/createAgentBlueprint
```

```
{
  "agentIdentityBlueprintId": "<blueprint-id>",
  "callbackUri": "https://example.com/api/messages",
  "tenantId": "<tenant-id>"
}
```

This service proxies registration to Teams Graph.

[Source implementation](https://github.com/microsoft/Agent365-devTools/blob/acaa86431a138a0ea556749dc4fa0899915b052c/src/Microsoft.Agents.A365.DevTools.Cli/Services/TeamsGraphBackendConfigurator.cs?utm_source=chatgpt.com)

## **6. Updated API client inventory**

| Client                  | Responsibility                                                                  |
| ----------------------- | ------------------------------------------------------------------------------- |
| `EntraClient`           | Authentication and token exchange                                               |
| `GraphClient`           | Applications, service principals, identities, users, permissions and publishing |
| `ArmClient`             | Azure infrastructure and traditional bot resources                              |
| `TeamsAuthClient`       | Regional service discovery                                                      |
| `DeveloperPortalClient` | Teams app and bot registrations                                                 |
| `TeamsGraphClient`      | Teams-specific platform configuration                                           |
| `MosClient`             | App sideloading                                                                 |
| `Agent365Client`        | Blueprint messaging registration and agent tooling                              |
| `PartnerCenterClient`   | Public marketplace publishing                                                   |

**The main remaining gaps** are M365 admin center package uploads and access to non-public service contracts. Also, the A365 CLI's app-based non-AUI publishing flow is explicitly marked as not yet implemented in its current source; I would keep that separate from the working standalone blueprint registration flow.
