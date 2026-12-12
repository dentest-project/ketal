Feature: List the issue trackers of an organization
  Organization administrators see how their organization is connected to issue trackers.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permissions project create and project write
    And the organization "Acme" uses these issue trackers:
      | issue tracker | api url                  | user identifier  | access token |
      | jira          | https://acme.example.com | bot@acme.example | secret       |

  Scenario: An administrator lists the issue trackers
    Given I am signed in as Alice
    When I want to list the organization issue trackers with:
      | organization | Acme |
    Then the answer lists:
      | issue tracker | api url                  | user identifier  | access token |
      | jira          | https://acme.example.com | bot@acme.example | secret       |

  Scenario: Members who do not administrate the organization cannot see its issue trackers
    Given I am signed in as Bob
    When I want to list the organization issue trackers with:
      | organization | Acme |
    Then it fails because I am not allowed to administrate the organization
