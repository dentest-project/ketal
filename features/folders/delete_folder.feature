Feature: Delete a folder
  People allowed to write in a project delete its folders, with their sub-folders and features.
  The root folder cannot be deleted.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "root of Rocket" contains the folder "Archive"
    And "Specs" contains the folder "Billing"
    And "Billing" contains the feature "Pay"

  Scenario: Deleting a folder
    Given I am signed in as Alice
    When I want to delete the folder with:
      | folder | Specs |
    And I want to show the project folders with:
      | project | Rocket |
    Then the answer contains:
      | root folder's sub folders | Archive |

  Scenario: The features of a deleted folder are deleted too
    Given I am signed in as Alice
    When I want to delete the folder with:
      | folder | Specs |
    And I want to delete the feature with:
      | feature | Pay |
    Then it fails because the feature does not exist

  Scenario: The root folder cannot be deleted
    Given I am signed in as Alice
    When I want to delete the folder with:
      | folder | root of Rocket |
    Then it fails because the root folder cannot be changed

  Scenario: Members who may only read cannot delete folders
    Given I am signed in as Bob
    When I want to delete the folder with:
      | folder | Specs |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to delete the folder with:
      | folder | Specs |
    Then it fails because the project is archived
