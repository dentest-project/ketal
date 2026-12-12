Feature: Remove a user from a project
  Project administrators remove members from their project.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission write

  Scenario: An administrator removes a member
    Given I am signed in as Alice
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Bob    |
    And I want to list the project members with:
      | project | Rocket |
    Then the answer lists:
      | user  |
      | Alice |

  Scenario: A removed member can no longer read a private project
    Given I am signed in as Alice
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Bob    |
    And Bob wants to show the project with:
      | project slug | rocket |
    Then it fails because I am not allowed to read the project

  Scenario: The user is not a member
    Given I am signed in as Alice
    When I want to remove a user from the project with:
      | project | Rocket  |
      | user    | Charlie |
    Then it fails because the user is not part of the project

  Scenario: Members who do not administrate the project cannot remove anyone
    Given I am signed in as Bob
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Alice  |
    Then it fails because I am not allowed to administrate the project

  Scenario: The last administrator cannot be removed
    Given I am signed in as Alice
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Alice  |
    Then it fails because the project needs an administrator

  Scenario: An administrator is removed once another member administrates the project
    Given Charlie is a member of the project "Rocket" with the permission admin
    And I am signed in as Charlie
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Alice  |
    Then it succeeds

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to remove a user from the project with:
      | project | Rocket |
      | user    | Bob    |
    Then it fails because the project is archived

  Scenario: The last administrator is removed from a project whose organization has an administrator
    Given Charlie created the organization "Acme"
    And Alice created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Charlie
    When I want to remove a user from the project with:
      | project | Launchpad |
      | user    | Alice     |
    Then it succeeds
