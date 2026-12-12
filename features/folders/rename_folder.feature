Feature: Rename a folder
  People allowed to write in a project rename its folders. The root folder keeps its name,
  and two folders of the same parent cannot have the same name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "root of Rocket" contains the folder "Archive"

  Scenario: Renaming a folder
    Given I am signed in as Alice
    When I want to rename the folder with:
      | folder | Specs          |
      | name   | Specifications |
    Then the answer contains:
      | name | Specifications |
      | slug | specifications |

  Scenario: The root folder cannot be renamed
    Given I am signed in as Alice
    When I want to rename the folder with:
      | folder | root of Rocket |
      | name   | Root           |
    Then it fails because the root folder cannot be changed

  Scenario: The parent already has a folder with this name
    Given I am signed in as Alice
    When I want to rename the folder with:
      | folder | Specs   |
      | name   | Archive |
    Then it fails because the folder already exists

  Scenario: Members who may only read cannot rename folders
    Given I am signed in as Bob
    When I want to rename the folder with:
      | folder | Specs          |
      | name   | Specifications |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to rename the folder with:
      | folder | Specs          |
      | name   | Specifications |
    Then it fails because the project is archived
