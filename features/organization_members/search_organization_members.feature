Feature: Search the members of an organization
  Organization administrators find their members by a part of their username, whatever its case.

  Background:
    Given these people are registered:
      | username  |
      | Alice     |
      | Alicia    |
      | Malicious |
      | Bob       |
    And Alice created the organization "Acme"
    And Alicia is a member of the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project write

  Scenario: An administrator searches the members
    Given I am signed in as Alice
    When I want to search the organization members with:
      | organization | Acme |
      | search       | ALI  |
    Then the answer lists:
      | username |
      | Alice    |
      | Alicia   |

  Scenario: An empty search finds nobody
    Given I am signed in as Alice
    When I want to search the organization members with:
      | organization | Acme    |
      | search       | nothing |
    Then the answer lists nothing

  Scenario: Members who do not administrate the organization cannot search its members
    Given I am signed in as Bob
    When I want to search the organization members with:
      | organization | Acme |
      | search       | ali  |
    Then it fails because I am not allowed to administrate the organization
