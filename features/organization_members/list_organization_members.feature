Feature: List the members of an organization
  Organization administrators see the members of their organization, with their permissions.
  Members without any permission can read the organization.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Charlie is a member of the organization "Acme" with the permissions project create and project write
    And Bob is a member of the organization "Acme"

  Scenario: An administrator lists the members
    Given I am signed in as Alice
    When I want to list the organization members with:
      | organization | Acme |
    Then the answer lists:
      | user    | permissions                   |
      | Alice   | admin                         |
      | Bob     | read                          |
      | Charlie | project create, project write |

  Scenario: Members who do not administrate the organization cannot see its members
    Given I am signed in as Charlie
    When I want to list the organization members with:
      | organization | Acme |
    Then it fails because I am not allowed to administrate the organization
