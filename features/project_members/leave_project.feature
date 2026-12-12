Feature: Leave a project
  Members leave the projects they no longer want to be part of.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission write

  Scenario: A member leaves the project
    Given I am signed in as Bob
    When I want to leave the project with:
      | project | Rocket |
    And I want to list my projects
    Then the answer lists nothing

  Scenario: Someone who is not a member
    Given Charlie is registered
    And I am signed in as Charlie
    When I want to leave the project with:
      | project | Rocket |
    Then it fails because I am not part of the project

  Scenario: The last administrator cannot leave the project
    Given I am signed in as Alice
    When I want to leave the project with:
      | project | Rocket |
    Then it fails because the project needs an administrator

  Scenario: An administrator leaves once another member administrates the project
    Given Charlie is registered
    And Charlie is a member of the project "Rocket" with the permission admin
    And I am signed in as Alice
    When I want to leave the project with:
      | project | Rocket |
    Then it succeeds

  Scenario: The last administrator leaves a project whose organization has an administrator
    Given Charlie is registered
    And Charlie created the organization "Acme"
    And Alice created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Alice
    When I want to leave the project with:
      | project | Launchpad |
    Then it succeeds
