Feature: Delete a project
  Project administrators delete their project with everything it contains.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Launch"

  Scenario: An administrator deletes the project
    Given I am signed in as Alice
    When I want to delete the project with:
      | project | Rocket |
    And I want to list my projects
    Then the answer lists nothing

  Scenario: Members who do not administrate the project cannot delete it
    Given I am signed in as Bob
    When I want to delete the project with:
      | project | Rocket |
    Then it fails because I am not allowed to administrate the project

  Scenario: Administrators of the organization delete its projects
    Given Dave is registered
    And Erin is registered
    And Dave created the organization "Acme"
    And Erin is a member of the organization "Acme" with the permission admin
    And Dave created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Erin
    When I want to delete the project with:
      | project | Launchpad |
    Then it succeeds
