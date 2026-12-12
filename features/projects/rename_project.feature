Feature: Rename a project
  Project administrators rename their project, which changes its slug.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permissions write

  Scenario: An administrator renames the project
    Given I am signed in as Alice
    When I want to rename the project with:
      | project | Rocket       |
      | title   | Space Rocket |
    Then the answer contains:
      | title | Space Rocket |
      | slug  | space-rocket |

  Scenario: Another project has the same slug
    Given I am signed in as Alice
    When I want to rename the project with:
      | project | Rocket  |
      | title   | Shuttle |
    Then it fails because the project already exists

  Scenario: Members who do not administrate the project cannot rename it
    Given I am signed in as Bob
    When I want to rename the project with:
      | project | Rocket       |
      | title   | Space Rocket |
    Then it fails because I am not allowed to administrate the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to rename the project with:
      | project | Rocket       |
      | title   | Space Rocket |
    Then it fails because the project is archived

  Scenario: Administrators of the organization rename its projects
    Given Dave is registered
    And Erin is registered
    And Dave created the organization "Acme"
    And Erin is a member of the organization "Acme" with the permission admin
    And Dave created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Erin
    When I want to rename the project with:
      | project | Launchpad    |
      | title   | Landing Zone |
    Then the answer contains:
      | title       | Landing Zone |
      | permissions | admin        |
